extends Node
## The score never decides a battle. Duck its level briefly to let a warning or cadence speak.

const BUSES := ["Music","Puzzle SFX","Combat SFX","Warning UI","Victory Jingle"]
## Assign the same stream to keep its place across screens, or leave a slot silent.
@export var music_slots: Dictionary[String, AudioStream] = {}
@onready var score: AudioStreamPlayer = $Score
var cue_map := {}
var muted := false
var mixer_initialized := false
var resting_db := 0.0
var duck: Tween
var fade_jingle: Tween
var duck_db := 0.0:
	set(value):
		duck_db=value
		score.volume_db=resting_db+duck_db

func set_context(id: String) -> void:
	var stream: AudioStream = music_slots.get(id)
	if score.stream != stream:
		score.stop()
		score.stream = stream

func set_levels(music_db: float, effects_db: float) -> void:
	# User gain sits after the authored bus mix; changing it cannot erase a warning duck.
	_set_gain("Music Level", music_db)
	_set_gain("Effects Level", effects_db)

func _set_gain(bus: StringName, value: float) -> void:
	var index := AudioServer.get_bus_index(bus)
	AudioServer.set_bus_volume_db(index, clampf(value, -40.0, 0.0))
	AudioServer.set_bus_mute(index, value <= -40.0)

func mix(silent: bool, resting: bool, started: bool) -> void:
	if not mixer_initialized or silent!=muted:
		mixer_initialized=true
		muted=silent
		for bus in BUSES:
			AudioServer.set_bus_mute(AudioServer.get_bus_index(bus),muted)
		if muted: cancel_cues()
	resting_db=-3.0 if resting else 0.0
	score.volume_db=resting_db+duck_db
	if started and score.stream and not score.playing:
		score.play()

func cue(key: String) -> void:
	if muted: return
	var clip := str(cue_map.get(key,key))
	var player := get_node_or_null(NodePath("Effects/"+clip)) as AudioStreamPlayer
	if not player or not player.stream: return
	if key=="victory":
		if fade_jingle: fade_jingle.kill()
		player.volume_db=0.0
	if key=="victory" or key=="warning":
		if duck: duck.kill()
		duck=create_tween()
		var depth:=-6.0 if key=="victory" else -2.5
		duck.tween_property(self,"duck_db",depth,.045)
		duck.tween_interval(maxf(.0,player.stream.get_length()-.12))
		duck.tween_property(self,"duck_db",0.0,.22)
	player.play()

func leave_camp() -> void:
	# An early deck choice can fade the last notes without delaying the next well.
	for player in $Effects.get_children():
		if player!=$Effects/victory: player.stop()
	if $Effects/victory.playing:
		if fade_jingle: fade_jingle.kill()
		fade_jingle=create_tween()
		fade_jingle.tween_property($Effects/victory,"volume_db",-40.0,.13)
		fade_jingle.tween_callback($Effects/victory.stop)
	if duck: duck.kill()
	duck=create_tween()
	duck.tween_property(self,"duck_db",0.0,.20)

func cancel_cues() -> void:
	if fade_jingle: fade_jingle.kill()
	if duck: duck.kill()
	duck_db=0
	for player in $Effects.get_children():
		player.stop()

func stop_all() -> void:
	cancel_cues()
	score.stop()
