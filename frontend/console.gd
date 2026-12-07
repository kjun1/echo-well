extends Control
## Coordinates input, time and the current connection. World state stays in the Rust process.

@onready var panel=$Cockpit
@onready var link=$LocalRuntime
@onready var audio=$Soundscape
var prefs:=ConfigFile.new()
var ticket:=""
var queued_new:=false
var run_seed: int = -1
var reconnecting := false
var actions:Array[Dictionary]=[]
var elapsed := 0.0
var held := {}
var last_was_wait := false
var window_active := true
const PERIOD := 0.1
const REPEAT_DELAY := 0.17
const REPEAT_INTERVAL := 0.065
const BUFFER_LIMIT := 3
const REPEATABLE := ["left", "right", "soft_drop"]
const INPUTS:={"move_left":"left","move_right":"right","flip":"flip","soft_drop":"soft_drop","hard_drop":"hard_drop","primary":"primary","pause":"pause","restart":"new","mute":"mute","pick_1":"pick:0","pick_2":"pick:1","pick_3":"pick:2","pick_4":"pick:3"}

func _ready() -> void:
	prefs.load("user://preferences.cfg")
	panel.muted=bool(prefs.get_value("audio","muted",false))
	panel.command_requested.connect(_choose)
	panel.hold_changed.connect(_hold_input)
	panel.arena.cue.connect(audio.cue)
	link.observed.connect(_observation)
	link.disconnected.connect(_offline)
	get_window().focus_exited.connect(_unfocus)
	get_window().focus_entered.connect(_focus_returned)
	link.connect_local()
	_refresh()

func _refresh() -> void:
	audio.mix(panel.muted or not window_active,panel.paused or panel.phase()!="playing",not panel.fresh)
	panel.refresh_menu()

func _focus_returned() -> void:
	window_active=true
	_refresh()

func _unfocus() -> void:
	window_active=false
	# A reply may change fronts while hidden; it must not resume the clock.
	panel.paused=true
	queued_new=false
	_clear_input()
	elapsed=0
	_refresh()

func _offline(reason:String) -> void:
	panel.arena.cancel_ending()
	audio.cancel_cues()
	panel.offline=reason
	panel.paused=true
	queued_new=false
	ticket=""
	_clear_input()
	elapsed=0
	_refresh()

func _observation(message:Dictionary) -> void:
	if not message.ok:
		_clear_input()
		if ticket in ["step","choose_reward"] and link.request({"op":"snapshot"}):
			ticket="snapshot"
		else:
			_offline(str(message.get("error",tr("Command rejected."))))
		return
	var s:Variant=message.get("snapshot")
	if not s is Dictionary or not s.has("stage_id") or not s.has("tiles") or not s.has("catch_ready") or not s.has("relics") or not message.get("events") is Array or not message.get("legal") is Array:
		_offline(tr("Incompatible battle server."))
		return
	var previous:String=panel.phase()
	var old_piece:Variant=panel.state.get("active")
	var new_context:bool=ticket in ["new","choose_reward"] or run_seed!=int(message.seed)
	run_seed=int(message.seed)
	if ticket=="choose_reward": audio.leave_camp()
	elif new_context: audio.cancel_cues()
	audio.cue_map = s.cues
	panel.observe(s,message.legal,message.events,new_context,reconnecting)
	reconnecting=false
	if previous=="reward" and panel.phase()=="playing":
		audio.cue("reward")
	if panel.phase()!="playing" or old_piece==null or s.active==null or old_piece.id!=s.active.id or ticket in ["new","choose_reward"]:
		_clear_input()
	if panel.phase()!="playing":
		elapsed=0
	ticket=""
	_send_restart()
	_dispatch()
	audio.mix(panel.muted or not window_active,panel.paused or panel.phase()!="playing",not panel.fresh)

func _clear_input() -> void:
	actions.clear()
	held.clear()

func _playing() -> bool:
	return window_active and not panel.paused and not panel.fresh and panel.phase()=="playing" and panel.offline.is_empty() and not queued_new

func _process(delta: float) -> void:
	if not _playing():
		elapsed=0
		return
	# Carry the fractional frame on time. While one tick is due, stop accumulating debt.
	if elapsed<PERIOD:
		elapsed=PERIOD if delta>=PERIOD else minf(elapsed+delta,PERIOD+.025)
	for action in held.keys():
		held[action]-=delta
		if held[action]<=0:
			held[action]=REPEAT_INTERVAL
			_queue_action(action,true)
	_dispatch()

func _queue_action(action: String, automatic:=false) -> void:
	if not _playing() or ticket in ["new","choose_reward","snapshot"] or panel.state.active==null:
		return
	if automatic:
		# Keep at most one pending repeat per held key, even if replies are slow.
		if actions.any(func(item): return item.action==action): return
	else:
		# An intentional press has priority over an unsent repeat.
		actions=actions.filter(func(item): return not item.repeat)
	if actions.size()<BUFFER_LIMIT and (link.pending or action in panel.legal):
		actions.append({"id":panel.state.active.id,"action":action,"repeat":automatic})

func _dispatch() -> void:
	if not _playing() or link.pending or ticket in ["new","choose_reward","snapshot"]:
		return
	while not actions.is_empty() and (actions.front().id!=panel.state.active.id or actions.front().action not in panel.legal):
		actions.pop_front()
	var due := elapsed>=PERIOD
	if actions.is_empty() and not due:
		return
	# Alternate turns when a slow link has both gravity and a player command waiting.
	var wait_turn := due and (actions.is_empty() or not last_was_wait)
	var action := "wait" if wait_turn else str(actions.pop_front().action)
	if link.request({"op":"step","action":action}):
		ticket="step"
		last_was_wait=wait_turn
		if wait_turn:
			elapsed-=PERIOD
		elif action=="flip":
			audio.cue("flip")

func _end_hold(action: String) -> void:
	held.erase(action)
	actions=actions.filter(func(item): return not (item.repeat and item.action==action))

func _hold_input(action: String, pressed: bool) -> void:
	if not pressed:
		_end_hold(action)
		return
	if not _playing() or action in held:
		return
	if action=="left": _end_hold("right")
	if action=="right": _end_hold("left")
	held[action]=REPEAT_DELAY
	_choose(action)

func _input(event: InputEvent) -> void:
	if event is InputEventKey and event.echo:
		get_viewport().set_input_as_handled()
		return
	for binding in INPUTS:
		var action: String=INPUTS[binding]
		if event.is_action_pressed(binding):
			if action in REPEATABLE:
				_hold_input(action,true)
			else:
				_choose(action)
			get_viewport().set_input_as_handled()
			return
		if action in REPEATABLE and event.is_action_released(binding):
			_hold_input(action,false)
			get_viewport().set_input_as_handled()
			return

func _choose(action:String) -> void:
	if not window_active: return
	if action=="mute":
		panel.muted=not panel.muted
		prefs.set_value("audio","muted",panel.muted)
		prefs.save("user://preferences.cfg")
		_refresh()
		return
	if not panel.offline.is_empty():
		if action=="primary":
			panel.offline=""
			panel.fresh=true
			panel.paused=true
			panel.state={}
			reconnecting=true
			link.connect_local()
			_refresh()
		return
	if panel.state.is_empty(): return
	if panel.arena.ending() and action!="new": return
	if action=="new" or action=="primary" and panel.phase() in ["won","lost"]:
		_clear_input()
		queued_new=true
		_send_restart()
		return
	if queued_new or ticket in ["new","choose_reward"]: return
	if panel.phase()=="reward":
		if action.begins_with("pick:"):
			var i:=int(action.trim_prefix("pick:"))
			if i>=0 and i<panel.state.offers.size():
				if link.request({"op":"choose_reward","reward":panel.state.offers[i].id,"battle":int(panel.state.battle)}):
					ticket="choose_reward"
					_clear_input()
					elapsed=0
					panel.paused=false
		return
	if panel.phase()!="playing": return
	if action=="primary" or action=="pause" and not panel.fresh or action=="hard_drop" and panel.fresh:
		panel.fresh=false
		panel.paused=not panel.paused
		_clear_input()
		elapsed=0
		_refresh()
	elif action in ["left","right","flip","soft_drop","hard_drop"]:
		_queue_action(action)
		_dispatch()

func _send_restart() -> void:
	if window_active and queued_new and link.request({"op":"new"}):
		panel.arena.cancel_ending()
		audio.cancel_cues()
		ticket="new"
		queued_new=false
		panel.paused=false
		panel.fresh=false
		elapsed=0
		_refresh()
