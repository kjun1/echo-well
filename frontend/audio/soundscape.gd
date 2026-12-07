extends Node
## The score never decides a battle. Duck its level briefly to let a warning or cadence speak.

const BUSES := ["Music","Puzzle SFX","Combat SFX","Warning UI","Victory Jingle"]
## Assign the same stream to keep its place across screens, or leave a slot silent.
@export var playlist: Resource
@onready var voices: Array[AudioStreamPlayer] = [$Score, $Crossfade]
var transition: Tween
var context := ""
var music_active := false
@onready var dynamics_bus := AudioServer.get_bus_index("Score Dynamics")
var cue_map := {}
var muted := false
var mixer_initialized := false
var resting_db := 0.0
var duck: Tween
var fade_jingle: Tween
var jingle: AudioStreamPlayer
var duck_db := 0.0:
	set(value):
		duck_db=value
		AudioServer.set_bus_volume_db(dynamics_bus, resting_db + duck_db)

func set_context(id: String) -> void:
	if context == id:
		return
	context = id
	if music_active:
		_transition_score()

func _transition_score() -> void:
	var stream: AudioStream = playlist.slots.get(context)
	var incoming: AudioStreamPlayer
	for voice in voices:
		if stream and voice.stream == stream and voice.playing:
			incoming = voice
			break
	if stream and not incoming:
		incoming = voices[0]
		if incoming.playing and (not voices[1].playing or voices[1].volume_linear < incoming.volume_linear):
			incoming = voices[1]
		incoming.stop()
		incoming.stream = stream
		incoming.volume_linear = 0
		incoming.play()
	if transition:
		transition.kill()
	transition = create_tween().set_parallel()
	for voice in voices:
		if voice == incoming:
			transition.tween_property(voice, "volume_linear", 1.0, playlist.fade_seconds)
		elif voice.playing:
			transition.tween_property(voice, "volume_linear", 0.0, playlist.fade_seconds)
			transition.tween_callback(voice.stop).set_delay(playlist.fade_seconds)
	if not incoming and not voices.any(func(v): return v.playing):
		transition.kill()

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
	AudioServer.set_bus_volume_db(dynamics_bus, resting_db + duck_db)
	if music_active != started:
		music_active = started
		if started: _transition_score()
		else: stop_all()

func cue(key: String) -> void:
	if muted: return
	var clip := str(cue_map.get(key,key))
	var player := get_node_or_null(NodePath("Effects/"+clip)) as AudioStreamPlayer
	if not player or not player.stream: return
	if player == jingle or key == "victory":
		if fade_jingle: fade_jingle.kill()
		if jingle: jingle.volume_db=0.0
		jingle=null
	if key=="victory":
		jingle=player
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
		if player!=jingle: player.stop()
	if jingle and jingle.playing:
		if fade_jingle: fade_jingle.kill()
		fade_jingle=create_tween()
		fade_jingle.tween_property(jingle,"volume_db",-40.0,.13)
		fade_jingle.tween_callback(jingle.stop)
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
	music_active = false
	if transition: transition.kill()
	for voice in voices: voice.stop()
