extends SceneTree
## Exercise Classic and Expedition with the same keyboard, mouse and WebSocket path as a player.

var console = preload("res://main.tscn").instantiate()
var deadline := 0

func _initialize() -> void:
	root.add_child(console)
	deadline = Time.get_ticks_msec() + 40000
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
	await _expedition()

func _expedition() -> void:
	_press(KEY_P)
	_press(KEY_E)
	while console.panel.run.is_empty():
		await process_frame
	# Fix only the initial seed through the public protocol. All gameplay uses UI controls.
	await _seed_expedition(9)
	for stage_number in range(1,4):
		await _drop_until_stage_ends()
		var run: Dictionary = console.panel.run
		if run.stage != stage_number or run.summary.size() != stage_number or not run.summary.back().success:
			_fail("seeded expedition did not clear stage %d" % stage_number)
			return
		var held_tick: int = console.panel.snapshot.tick
		_press(KEY_SPACE)
		await create_timer(0.22).timeout
		if console.panel.snapshot.tick != held_tick:
			_fail("the clock advanced while the stage was closed")
			return
		if stage_number < 3:
			var reward := "triads" if stage_number == 1 else "spool"
			var offers: Array = run.offers
			var index := offers.find_custom(func(offer): return offer.id == reward)
			if run.phase != "reward" or index < 0:
				_fail("expected a reward between stages")
				return
			if stage_number == 1:
				var mouse := InputEventMouseButton.new()
				mouse.button_index = MOUSE_BUTTON_LEFT
				mouse.position = console.panel._offer_area(index).get_center()
				mouse.pressed = true
				# Deliver viewport coordinates even when there is no native window.
				root.push_input(mouse, true)
				mouse = mouse.duplicate()
				mouse.pressed = false
				root.push_input(mouse, true)
			else:
				_press([KEY_1, KEY_2, KEY_3][index])
			while console.panel.run.stage == stage_number:
				await process_frame
			if not console.panel.run.build[reward] or console.panel.snapshot.placed != 0:
				_fail("reward selection did not change the next well")
				return
	if console.panel.run.phase != "won":
		_fail("clearing all stages did not show the completed expedition")
		return
	_press(KEY_ENTER)
	while console.panel.run.stage != 1:
		await process_frame
	await _seed_expedition(0)
	await _drop_until_stage_ends()
	if console.panel.run.phase != "lost":
		_fail("expected the loss screen after the entrance was blocked")
		return
	_press(KEY_C)
	while not console.panel.run.is_empty():
		await process_frame
	# Finish playing the last clear sound before destroying the audio driver.
	await create_timer(0.4).timeout
	print("Godot expedition OK: stage goals, mouse and keyboard rewards, win, retry, loss, back to Classic")
	quit()

func _seed_expedition(seed_value: int) -> void:
	while console.link.pending:
		await process_frame
	console.link.request({"op":"new_run","seed":seed_value})
	while console.link.pending:
		await process_frame

func _drop_until_stage_ends() -> void:
	while console.panel.run.phase == "playing":
		var placed: int = console.panel.snapshot.placed
		_press(KEY_SPACE)
		while console.panel.snapshot.placed == placed:
			await process_frame

func _fail(message: String) -> void:
	printerr(message)
	quit(1)
