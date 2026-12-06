extends Node
## An original garage loop and transient action cues. Neither drives simulation time.

var music := AudioStreamPlayer.new()
var voices: Array[AudioStreamPlayer] = []
var clips := {}
var voice_index := 0
var muted := false
var started := false

func _ready() -> void:
	add_child(music)
	music.volume_db = -15.0
	var backing := AudioStreamOggVorbis.load_from_file("res://music/slipstream.ogg")
	if backing:
		backing.loop = true
		music.stream = backing
	for i in 4:
		var voice := AudioStreamPlayer.new()
		add_child(voice)
		voice.volume_db = -10.5
		voices.append(voice)
	for cue in ["cut","fold","bloom","hit","lock","reward","flip"]:
		clips[cue] = _synthesize(cue)

func mix(is_muted: bool, resting: bool, has_started: bool) -> void:
	muted = is_muted
	started = has_started
	music.volume_db = -23.0 if resting else -15.0
	if muted:
		for voice in voices:
			voice.stop()
	if not muted and started and music.stream and not music.playing:
		music.play()
	music.stream_paused = muted or not started

func cue(name_of_sound: String) -> void:
	if muted or not clips.has(name_of_sound):
		return
	var voice := voices[voice_index]
	voice_index = (voice_index+1) % voices.size()
	voice.stream = clips[name_of_sound]
	voice.play()

func stop_all() -> void:
	music.stop()
	for voice in voices:
		voice.stop()

func _exit_tree() -> void:
	stop_all()

func _synthesize(kind: String) -> AudioStreamWAV:
	var settings: Array = {"cut":[810,0.16,-370], "fold":[278,0.21,75], "bloom":[510,0.32,395], "hit":[126,0.24,-65], "lock":[184,0.08,-55], "reward":[585,0.35,310], "flip":[694,0.07,-50]}[kind]
	var frequency := float(settings[0])
	var duration := float(settings[1])
	var rate := 22050
	var frames := roundi(rate*duration)
	var data := PackedByteArray()
	data.resize(frames*2)
	for i in frames:
		var t := float(i)/rate
		var phase: float = TAU*(frequency*t+0.5*settings[2]*t*t/duration)
		var env := minf(1,t/.004) * pow(1.0-t/duration,2)
		var value := sin(phase+0.12*sin(phase*3)) + 0.24*sin(phase*2.01)
		data.encode_s16(i*2, roundi(21500*env*value))
	var out := AudioStreamWAV.new()
	out.mix_rate = rate
	out.format = AudioStreamWAV.FORMAT_16_BITS
	out.data = data
	return out
