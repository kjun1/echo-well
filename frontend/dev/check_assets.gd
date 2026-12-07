extends SceneTree
## Check real Godot resources against the same catalog used by the native player.
const RIGS = preload("res://actors/rigs.tres")
const SOUND = preload("res://audio/soundscape.tscn")

func _initialize() -> void:
	call_deferred("_check")

func _check() -> void:
	var data = JSON.parse_string(FileAccess.get_file_as_string(OS.get_cmdline_user_args()[0]))
	if not data is Dictionary:
		printerr("Cannot read the runtime's presentation manifest.")
		quit(1)
		return
	var audio = SOUND.instantiate()
	root.add_child(audio)
	for id in data.rigs:
		var frames: SpriteFrames = RIGS.rigs.get(id)
		if not frames or frames.get_frame_count("idle") < 1:
			printerr("No playable actor rig: ", id)
			quit(1)
			return
	for cue in data.cues:
		var clip := audio.get_node_or_null("Effects/" + data.cues[cue]) as AudioStreamPlayer
		if not clip or not clip.stream:
			printerr("Missing sound for ", cue, ": ", data.cues[cue])
			quit(1)
			return
	# Assign a different stream to a slot, cross to it, interrupt the fade, then enter silence.
	audio.playlist = audio.playlist.duplicate()
	audio.playlist.slots = audio.playlist.slots.duplicate()
	audio.playlist.slots["boss"] = preload("res://assets/audio/battle.ogg").duplicate()
	audio.playlist.slots["title"] = null
	audio.set_context("battle")
	audio.mix(false, false, true)
	audio.set_context("boss")
	if not audio.voices.all(func(v): return v.playing) or audio.voices[0].stream == audio.voices[1].stream:
		printerr("Boss assignment did not start an independent score.")
		quit(1)
		return
	audio.set_context("battle")
	audio.set_context("title")
	await create_timer(audio.playlist.fade_seconds + 0.2).timeout
	if audio.voices.any(func(v): return v.playing):
		printerr("A score remained audible in an unassigned scene.")
		quit(1)
		return
	quit()
