extends Resource
## A missing stream is intentional silence. Looping belongs to the imported stream.
@export var slots: Dictionary[String, AudioStream]
@export_range(0.05, 5.0) var fade_seconds := 0.45
