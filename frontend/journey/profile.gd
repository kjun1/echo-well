extends RefCounted
## The profile owns finished voyages and the kits they unlock, never a live build.

const PATH := "user://profile.json"
const Disk = preload("res://journey/checkpoint.gd")
var voyages: Array = []
var crews: Array = []
var kits: Array = []
var read_error := OK

func _init() -> void:
	if not FileAccess.file_exists(PATH): return
	var file := FileAccess.open(PATH, FileAccess.READ)
	if not file:
		read_error = FileAccess.get_open_error()
		return
	var data: Variant = JSON.parse_string(file.get_as_text())
	if not data is Dictionary or data.get("version") != 1 or not data.get("voyages") is Array or not data.get("crews") is Array or not data.get("kits") is Array:
		read_error = ERR_FILE_CORRUPT
		return
	for row in data.voyages:
		if not row is Dictionary or not row.has_all(["id", "hero", "route", "won", "fronts", "date"]):
			read_error = ERR_FILE_CORRUPT
			return
	voyages = data.voyages
	crews = data.crews
	kits = data.kits

func available(kit: Dictionary) -> bool:
	return kit.id in kits or voyages.size() >= int(kit.unlock_after_runs)

func record(token: String, s: Dictionary) -> Error:
	if read_error != OK: return read_error
	if voyages.any(func(row): return row.id == token): return OK
	var next := voyages.duplicate()
	var next_crews := crews.duplicate()
	var next_kits := kits.duplicate()
	next.append({"id":token, "date":Time.get_date_string_from_system(), "hero":s.hero_name,
		"loadout":s.loadout_id, "route":s.run_name, "run":s.run_id, "won":s.phase=="won",
		"fronts":s.summary.filter(func(f): return f.won).size()})
	for kit in s.loadouts:
		if next.size() >= int(kit.unlock_after_runs):
			if kit.id not in next_kits: next_kits.append(kit.id)
			if kit.hero_id not in next_crews: next_crews.append(kit.hero_id)
	var data := {"version":1, "voyages":next, "crews":next_crews, "kits":next_kits}
	var error := Disk.replace_file(PATH, JSON.stringify(data))
	if error == OK:
		voyages = next
		crews = next_crews
		kits = next_kits
	return error

func summary(row: Dictionary) -> String:
	return "%s  ·  %s  ·  %s  ·  %d fronts passed" % [row.hero, row.route, tr("Victory") if row.won else tr("Defeat"), int(row.fronts)]

func last_result() -> String:
	if read_error != OK: return tr("Voyage records could not be read: ") + error_string(read_error)
	return tr("Last voyage: ") + summary(voyages.back()) if not voyages.is_empty() else ""
