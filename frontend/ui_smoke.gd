extends SceneTree
## Verify locking, pause, resume and restart by sending key events to the playable scene.

var console = preload("res://main.tscn").instantiate()
var deadline := 0

func _initialize() -> void:
	root.add_child(console)
	deadline = Time.get_ticks_msec() + 10000
	call_deferred("_exercise")

func _process(_delta: float) -> bool:
	if Time.get_ticks_msec() > deadline:
		_fail("UI did not reach the expected state")
	return false

func _press(code: Key) -> void:
	var event := InputEventKey.new()
	event.keycode = code
	event.pressed = true
	Input.parse_input_event(event)
	Input.flush_buffered_events()
	event = event.duplicate()
	event.pressed = false
	Input.parse_input_event(event)
	Input.flush_buffered_events()

func _exercise() -> void:
	while console.panel.snapshot.is_empty():
		await process_frame
	_press(KEY_ENTER)
	_press(KEY_LEFT)
	while console.panel.snapshot.active.x != 1:
		await process_frame
	_press(KEY_SPACE)
	while console.panel.snapshot.placed != 1:
		await process_frame
	_press(KEY_P)
	while console.link.pending:
		await process_frame
	var paused_tick: int = console.panel.snapshot.tick
	await create_timer(0.35).timeout
	if console.panel.snapshot.tick != paused_tick:
		_fail("pause advanced simulation")
		return
	_press(KEY_P)
	while not (console.link.pending and console.ticket == "step"):
		await process_frame
	_press(KEY_R)
	while console.panel.snapshot.placed != 0:
		await process_frame
	if console.paused or console.panel.snapshot.active == null:
		_fail("restart failed during an in-flight step")
		return
	print("Godot UI integration OK: enter, left, hard drop, pause, resume, restart")
	quit()

func _fail(message: String) -> void:
	printerr(message)
	quit(1)
