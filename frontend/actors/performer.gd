@tool
extends AnimatedSprite2D
## Action clips use the timing authored in LibreSprite; only idle loops during battle.

const LIBRARY = preload("res://actors/rigs.tres")
var actor_id := ""
var terminal := false

func _ready() -> void:
	if not Engine.is_editor_hint():
		animation_finished.connect(_rest)

func equip(id: String, tint := Color.WHITE) -> bool:
	if id != actor_id:
		if not LIBRARY.rigs.has(id):
			push_error("No SpriteFrames resource for actor: "+id)
			return false
		sprite_frames = LIBRARY.rigs[id]
		actor_id = id
		terminal = false
		play("idle")
	self_modulate = tint
	return true

func act(tag: String, hold := false) -> void:
	if not sprite_frames or not sprite_frames.has_animation(tag):
		return
	terminal = hold
	animation = tag
	set_frame_and_progress(0, 0)
	play()

func _rest() -> void:
	if not terminal:
		play("idle")
