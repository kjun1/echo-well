extends Node2D

const ConsoleView = preload("res://panel.gd")
const Link = preload("res://link.gd")
const Sonics = preload("res://sonics.gd")
const PERIOD := 0.1
const MAX_QUEUE := 3
const PREFS_PATH := "user://console.cfg"

var panel := ConsoleView.new()
var link := Link.new()
var sound := Sonics.new()
var clock := 0.0
var queue: Array[String] = []
var ticket := ""
var paused := true
var fresh := true
var failure := ""
var best := 0
var muted := false
var prefs := ConfigFile.new()
var queued_start := ""

func _ready() -> void:
	if FileAccess.file_exists(PREFS_PATH):
		prefs.load(PREFS_PATH)
	else:
		# Godot named the alpha's user data directory after its original window title.
		var parent_dir := OS.get_user_data_dir().get_base_dir()
		var legacy_path := parent_dir.path_join("Echo Well — 反響井戸/console.cfg")
		if FileAccess.file_exists(legacy_path) and prefs.load(legacy_path) == OK:
			prefs.save(PREFS_PATH)
	best = int(prefs.get_value("play", "best", 0))
	muted = bool(prefs.get_value("audio", "muted", false))
	add_child(panel)
	add_child(link)
	add_child(sound)
	link.reply.connect(_on_reply)
	link.failed.connect(_on_fail)
	get_window().focus_exited.connect(_on_focus_out)
	link.start()
	_refresh()

func _on_focus_out() -> void:
	if not fresh:
		paused = true
		queue.clear()
		_refresh()

func _on_fail(reason: String) -> void:
	failure = reason
	paused = true
	queued_start = ""
	ticket = ""
	queue.clear()
	_refresh()

func _on_reply(data: Dictionary) -> void:
	if not data.ok:
		queue.clear()
		if ticket == "choose_reward" and link.request({"op":"snapshot"}):
			ticket = "snapshot"
			return
		if ticket != "step":
			_on_fail(str(data.get("error", "The server rejected the request.")))
		ticket = ""
		_send_queued_start()
		return
	if not data.get("snapshot") is Dictionary or not data.get("events") is Array or not data.get("legal") is Array:
		_on_fail("Unexpected response from the server.")
		return
	panel.observe(data.snapshot)
	panel.legal = data.legal
	panel.run = data.get("run", {})
	if ticket in ["new", "new_run", "choose_reward"]:
		panel.reset_effects()
	if panel.run.is_empty() and panel.snapshot.score > best:
		best = int(panel.snapshot.score)
		prefs.set_value("play", "best", best)
		prefs.save(PREFS_PATH)
	for event in data.events:
		if event.type == "locked":
			panel.impact(event)
			if not muted:
				sound.chime(42, 0.10)
		elif event.type == "clear":
			panel.echo(event)
	if panel.snapshot.over or not panel.accepts_steps():
		queue.clear()
		clock = 0.0
	ticket = ""
	_send_queued_start()
	_refresh()

func _refresh() -> void:
	panel.best = best
	panel.muted = muted
	panel.fresh = fresh
	panel.paused = paused
	panel.failure = failure
	panel.queue_redraw()

func _process(delta: float) -> void:
	var wave: int = panel.animate(delta)
	if wave > 0 and not muted:
		sound.chime(62 + mini(wave, 6) * 3, 0.32)
	if paused or link.stopped or not failure.is_empty() or panel.snapshot.is_empty() or panel.snapshot.over or not panel.accepts_steps():
		clock = 0.0
		return
	clock = minf(clock + delta, PERIOD * 2)
	if link.pending or clock < PERIOD:
		return
	clock -= PERIOD
	var action := "wait"
	if not queue.is_empty():
		action = queue.pop_front()
	if action not in panel.legal:
		action = "wait"
	if link.request({"op":"step", "action":action}):
		ticket = "step"
		if action == "flip" and not muted:
			sound.chime(72, 0.08)

func _input(event: InputEvent) -> void:
	if event is InputEventMouseMotion:
		panel.set_hover(panel.action_at(make_input_local(event).position))
	if event is InputEventMouseButton and event.button_index == MOUSE_BUTTON_LEFT and event.pressed:
		_choose(panel.action_at(make_input_local(event).position))
	if not event is InputEventKey or not event.pressed:
		return
	if event.echo and event.keycode not in [KEY_LEFT, KEY_RIGHT, KEY_DOWN, KEY_A, KEY_D, KEY_S]:
		return
	match event.keycode:
		KEY_LEFT, KEY_A: _choose("left")
		KEY_RIGHT, KEY_D: _choose("right")
		KEY_UP, KEY_W, KEY_X: _choose("flip")
		KEY_DOWN, KEY_S: _choose("soft_drop")
		KEY_SPACE: _choose("hard_drop")
		KEY_ENTER, KEY_KP_ENTER: _choose("primary")
		KEY_ESCAPE, KEY_P: _choose("pause")
		KEY_R: _choose("new")
		KEY_M: _choose("mute")
		KEY_E: _choose("expedition")
		KEY_C: _choose("classic")
		KEY_1, KEY_KP_1: _choose("pick:0")
		KEY_2, KEY_KP_2: _choose("pick:1")
		KEY_3, KEY_KP_3: _choose("pick:2")

func _choose(action: String) -> void:
	if action == "mute":
		muted = not muted
		if muted:
			sound.stop()
		prefs.set_value("audio", "muted", muted)
		prefs.save(PREFS_PATH)
		_refresh()
		return
	if not failure.is_empty():
		if action in ["primary", "new"]:
			failure = ""
			fresh = true
			panel.snapshot = {}
			panel.run = {}
			panel.reset_effects()
			link.start()
			_refresh()
		return
	if panel.snapshot.is_empty():
		return
	var run_ended: bool = panel.run.get("phase", "") in ["won","lost"]
	if action == "new" or (action == "primary" and ((panel.run.is_empty() and panel.snapshot.over) or run_ended)):
		queue.clear()
		queued_start = "new" if panel.run.is_empty() else "new_run"
		_send_queued_start()
		return
	if action in ["expedition", "classic"] and panel.can_switch_mode():
		queue.clear()
		queued_start = "new_run" if action == "expedition" else "new"
		_send_queued_start()
		return
	if ticket in ["new", "new_run", "choose_reward"] or not queued_start.is_empty():
		return
	if panel.run.get("phase") == "reward":
		if action.begins_with("pick:"):
			var index := int(action.trim_prefix("pick:"))
			var offers: Array = panel.run.offers
			if index >= 0 and index < offers.size():
				if link.request({"op":"choose_reward", "reward":offers[index].id, "stage":int(panel.run.stage)}):
					queue.clear()
					paused = false
					clock = 0.0
					ticket = "choose_reward"
					_refresh()
		return
	if not panel.accepts_steps():
		return
	if panel.snapshot.over:
		return
	if action in ["primary", "pause"] or (action == "hard_drop" and fresh):
		queue.clear()
		fresh = false
		paused = not paused
		clock = 0.0
		_refresh()
		return
	if not paused and queue.size() < MAX_QUEUE and action in panel.legal:
		queue.append(action)

func _send_queued_start() -> void:
	if not queued_start.is_empty() and link.request({"op":queued_start}):
		ticket = queued_start
		queued_start = ""
		fresh = false
		paused = false
		clock = 0.0
		_refresh()
