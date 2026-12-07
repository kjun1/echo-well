extends Control
## Each service scene binds the same authoritative choices, but owns its layout.
signal action(id: String, value: String)
@export var scenes: Dictionary[String, PackedScene]
var screen: Control
var kind := ""

func bind(state: Dictionary) -> void:
	if state.phase != kind:
		if screen:
			remove_child(screen)
			screen.queue_free()
		kind = state.phase
		screen = scenes[kind].instantiate()
		add_child(screen)
		screen.action.connect(action.emit)
	screen.bind(state)

func select_by_number(index: int) -> void:
	screen.select_by_number(index)
