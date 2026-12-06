extends Node
## The session's cue map names sounds; the mixer, not the simulation, controls their timing.

@onready var score: AudioStreamPlayer = $Score
var cue_map := {}

func mix(muted: bool, resting: bool, started: bool) -> void:
	for bus in ["Music", "Effects"]:
		AudioServer.set_bus_mute(AudioServer.get_bus_index(bus), muted)
	score.volume_db = -5.0 if resting else 0.0
	if started and not score.playing:
		score.play()

func cue(key: String) -> void:
	var clip := str(cue_map.get(key, key))
	var player := get_node_or_null(NodePath("Effects/" + clip)) as AudioStreamPlayer
	if player:
		player.play()

func stop_all() -> void:
	score.stop()
	for player in $Effects.get_children():
		player.stop()
