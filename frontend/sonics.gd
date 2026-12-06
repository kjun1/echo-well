extends AudioStreamPlayer
## Synthesize the game's sound cues from short sine waves.

var clips := {}

func _ready() -> void:
	volume_db = -10.0
	max_polyphony = 3

func chime(note: int, duration: float) -> void:
	var key := Vector2i(note, roundi(duration * 1000))
	if not clips.has(key):
		var clip := AudioStreamWAV.new()
		var rate := 22050
		var frames := int(rate * duration)
		var pcm := PackedByteArray()
		pcm.resize(frames * 2)
		var frequency := 440.0 * pow(2.0, (note - 69) / 12.0)
		for i in frames:
			var t := i / float(rate)
			var phase := TAU * frequency * t
			var env := minf(1.0, t / 0.006) * pow(1.0 - t / duration, 2.5)
			var value := sin(phase) * 0.72 + sin(phase * 2.01) * 0.18
			pcm.encode_s16(i * 2, roundi(28000.0 * env * value))
		clip.format = AudioStreamWAV.FORMAT_16_BITS
		clip.mix_rate = rate
		clip.data = pcm
		clips[key] = clip
	stream = clips[key]
	play()
