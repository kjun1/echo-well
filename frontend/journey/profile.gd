extends RefCounted
## The profile owns finished voyages and the kits they unlock, never a live build.

const PATH := "user://profile.json"
const Disk = preload("res://journey/checkpoint.gd")
var voyages: Array = []
var crews: Array = []
var kits: Array = []
var read_error := OK
var backup_path := ""

func _init() -> void:
	if not FileAccess.file_exists(PATH): return
	var file := FileAccess.open(PATH, FileAccess.READ)
	if not file:
		read_error = FileAccess.get_open_error()
		return
	var data: Variant = JSON.parse_string(file.get_as_text())
	if not data is Dictionary or data.get("version") != 1 or not data.get("voyages") is Array or not _valid_ids(data.get("crews")) or not _valid_ids(data.get("kits")):
		read_error = ERR_FILE_CORRUPT
		return
	var ids := {}
	for row in data.voyages:
		if not _valid_voyage(row) or ids.has(row.id):
			read_error = ERR_FILE_CORRUPT
			return
		ids[row.id] = true
	voyages = data.voyages
	crews = data.crews
	kits = data.kits

static func _valid_ids(items: Variant) -> bool:
	if not items is Array: return false
	var seen := {}
	for item in items:
		if not item is String or item.is_empty() or seen.has(item): return false
		seen[item] = true
	return true

static func _valid_voyage(row: Variant) -> bool:
	if not row is Dictionary or not row.get("won") is bool: return false
	for key in ["id","hero","loadout","run","route","date"]:
		if not row.get(key) is String or row[key].is_empty(): return false
	var fronts: Variant = row.get("fronts")
	return (fronts is int or fronts is float) and fronts >= 0 and fronts <= 255 and fronts == int(fronts)

func crew_available(kit: Dictionary) -> bool:
	return kit.hero_id in crews or voyages.size() >= int(kit.hero_unlock_after_runs)

func available(kit: Dictionary) -> bool:
	return crew_available(kit) and (kit.id in kits or voyages.size() >= int(kit.unlock_after_runs))

func recover() -> Error:
	if read_error == OK: return ERR_ALREADY_IN_USE
	var backup := "user://profile-%s.backup.json" % Crypto.new().generate_random_bytes(8).hex_encode()
	var error := DirAccess.copy_absolute(ProjectSettings.globalize_path(PATH), ProjectSettings.globalize_path(backup))
	if error != OK: return error
	backup_path = backup
	error = Disk.replace_file(PATH, JSON.stringify({"version":1,"voyages":[],"crews":[],"kits":[]}))
	if error == OK:
		read_error = OK
		voyages.clear()
		crews.clear()
		kits.clear()
	return error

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

		if next.size() >= int(kit.hero_unlock_after_runs) and kit.hero_id not in next_crews:
			next_crews.append(kit.hero_id)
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
