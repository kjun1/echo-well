extends CenterContainer
signal action(id: String, value: String)

func _ready() -> void:
	%Discard.pressed.connect(action.emit.bind("discard", ""))
	%Back.pressed.connect(action.emit.bind("back", ""))

func bind(profile: RefCounted, saved: bool, state: Dictionary) -> void:
	var rows := PackedStringArray()
	for i in range(profile.voyages.size()-1, -1, -1):
		var voyage: Dictionary = profile.voyages[i]
		rows.append("%s    %s" % [voyage.date, profile.summary(voyage)])
	%Log.text = "\n".join(rows) if not rows.is_empty() else tr("No completed voyages yet.")
	if profile.read_error != OK: %Log.text = profile.last_result()
	var crew_names := PackedStringArray()
	var kit_names := PackedStringArray()
	for kit in state.get("loadouts", []):
		if profile.available(kit):
			if kit.hero_name not in crew_names: crew_names.append(kit.hero_name)
			kit_names.append(kit.name)
	%Unlocks.text = tr("Crew: %s\nAvailable kits: %s") % [", ".join(crew_names), ", ".join(kit_names)]
	%Slot.text = tr("Active checkpoint: saved") if saved else tr("Active checkpoint: empty")
	%Discard.disabled = not saved
	%Back.grab_focus.call_deferred()
