extends Node2D

const Display = preload("res://panel.gd")
const LocalLink = preload("res://link.gd")
const Sound = preload("res://sonics.gd")
const PERIOD := 0.1

var panel := Display.new()
var link := LocalLink.new()
var audio := Sound.new()
var prefs := ConfigFile.new()
var ticket := ""
var queued_new := false
var actions: Array[Dictionary] = []
var elapsed := 0.0

func _ready() -> void:
	prefs.load("user://preferences.cfg")
	panel.muted = bool(prefs.get_value("audio","muted",false))
	add_child(panel)
	add_child(audio)
	add_child(link)
	panel.arena.cue_sound.connect(audio.cue)
	link.observed.connect(_observation)
	link.disconnected.connect(_offline)
	get_window().focus_exited.connect(_unfocus)
	link.connect_local()
	_mix()

func _mix() -> void:
	audio.mix(panel.muted,panel.paused or panel.phase()!="playing",not panel.fresh)

func _unfocus() -> void:
	if not panel.fresh and panel.phase()=="playing":
		panel.paused = true
		actions.clear()
		elapsed = 0
		_mix()

func _offline(reason: String) -> void:
	panel.offline = reason
	panel.paused = true
	actions.clear()
	queued_new = false
	ticket = ""
	elapsed = 0
	_mix()

func _observation(message: Dictionary) -> void:
	if not message.ok:
		actions.clear()
		if ticket in ["step","choose_reward"] and link.request({"op":"snapshot"}):
			ticket = "snapshot"
		else:
			_offline(str(message.get("error","Command rejected.")))
		return
	var state: Variant = message.get("snapshot")
	if not state is Dictionary or not state.has("battle") or not state.has("enemy") or not message.get("events") is Array or not message.get("legal") is Array:
		_offline("Incompatible battle server.")
		return
	var previous := panel.phase()
	panel.observe(state,message.legal,message.events,ticket in ["new","choose_reward"])
	if previous=="reward" and panel.phase()=="playing":
		audio.cue("reward")
	if panel.phase() != "playing":
		actions.clear()
		elapsed = 0
	ticket = ""
	_send_restart()
	_mix()

func _process(delta: float) -> void:
	if panel.paused or panel.fresh or panel.phase()!="playing" or not panel.offline.is_empty():
		elapsed=0
		return
	elapsed = minf(elapsed+delta,PERIOD*2)
	if link.pending or elapsed<PERIOD:
		return
	elapsed -= PERIOD
	var action := "wait"
	while not actions.is_empty():
		var input := actions.pop_front() as Dictionary
		if input.id == panel.state.active.id and input.action in panel.legal:
			action = input.action
			break
	if link.request({"op":"step","action":action}):
		ticket = "step"
		if action=="flip":
			audio.cue("flip")

func _input(e: InputEvent) -> void:
	if e is InputEventMouseMotion:
		panel.set_hover(panel.action_at(make_input_local(e).position))
	if e is InputEventMouseButton and e.button_index==MOUSE_BUTTON_LEFT and e.pressed:
		_choose(panel.action_at(make_input_local(e).position))
	if not e is InputEventKey or not e.pressed:
		return
	if e.echo and not e.keycode in [KEY_LEFT,KEY_RIGHT,KEY_DOWN,KEY_A,KEY_D,KEY_S]:
		return
	match e.keycode:
		KEY_ENTER, KEY_KP_ENTER: _choose("primary")
		KEY_ESCAPE, KEY_P: _choose("pause")
		KEY_LEFT, KEY_A: _choose("left")
		KEY_RIGHT, KEY_D: _choose("right")
		KEY_UP, KEY_W, KEY_X: _choose("flip")
		KEY_DOWN, KEY_S: _choose("soft_drop")
		KEY_SPACE: _choose("hard_drop")
		KEY_R: _choose("new")
		KEY_M: _choose("mute")
		KEY_1, KEY_KP_1: _choose("pick:0")
		KEY_2, KEY_KP_2: _choose("pick:1")
		KEY_3, KEY_KP_3: _choose("pick:2")

func _choose(action: String) -> void:
	if action == "mute":
		panel.muted = not panel.muted
		prefs.set_value("audio","muted",panel.muted)
		prefs.save("user://preferences.cfg")
		_mix()
		return
	if not panel.offline.is_empty():
		if action=="primary":
			panel.offline=""
			panel.fresh=true
			panel.paused=true
			panel.state={}
			panel.arena.reset(1)
			link.connect_local()
			_mix()
		return
	if panel.state.is_empty():
		return
	if action=="new" or action=="primary" and panel.phase() in ["won","lost"]:
		actions.clear()
		queued_new = true
		_send_restart()
		return
	if queued_new or ticket in ["new","choose_reward"]:
		return
	if panel.phase()=="reward":
		if action.begins_with("pick:"):
			var i := int(action.trim_prefix("pick:"))
			if i>=0 and i<panel.state.offers.size():
				if link.request({"op":"choose_reward","reward":panel.state.offers[i].id,"battle":int(panel.state.battle)}):
					ticket="choose_reward"
					actions.clear()
					elapsed=0
					panel.paused=false
		return
	if panel.phase()!="playing":
		return
	if action=="primary" or action=="pause" and not panel.fresh or action=="hard_drop" and panel.fresh:
		panel.fresh=false
		panel.paused=not panel.paused
		actions.clear()
		elapsed=0
		_mix()
	elif not panel.paused and action in panel.legal and actions.size()<3:
		actions.append({"id":panel.state.active.id,"action":action})

func _send_restart() -> void:
	if queued_new and link.request({"op":"new"}):
		ticket="new"
		queued_new=false
		panel.paused=false
		panel.fresh=false
		elapsed=0
