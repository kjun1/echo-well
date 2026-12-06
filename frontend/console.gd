extends Control
## Coordinates input, time and the current connection. World state stays in the Rust process.

@onready var panel=$Cockpit
@onready var link=$LocalRuntime
@onready var audio=$Soundscape
var prefs:=ConfigFile.new()
var ticket:=""
var queued_new:=false
var actions:Array[Dictionary]=[]
var elapsed:=0.0
const PERIOD:=0.1
const INPUTS:={"move_left":"left","move_right":"right","flip":"flip","soft_drop":"soft_drop","hard_drop":"hard_drop","primary":"primary","pause":"pause","restart":"new","mute":"mute","pick_1":"pick:0","pick_2":"pick:1","pick_3":"pick:2"}

func _ready() -> void:
	prefs.load("user://preferences.cfg")
	panel.muted=bool(prefs.get_value("audio","muted",false))
	panel.command_requested.connect(_choose)
	panel.arena.cue.connect(audio.cue)
	link.observed.connect(_observation)
	link.disconnected.connect(_offline)
	get_window().focus_exited.connect(_unfocus)
	link.connect_local()
	_refresh()

func _refresh() -> void:
	audio.mix(panel.muted,panel.paused or panel.phase()!="playing",not panel.fresh)
	panel.refresh_menu()

func _unfocus() -> void:
	if not panel.fresh and panel.phase()=="playing":
		panel.paused=true
		actions.clear()
		elapsed=0
		_refresh()

func _offline(reason:String) -> void:
	panel.offline=reason
	panel.paused=true
	queued_new=false
	ticket=""
	actions.clear()
	elapsed=0
	_refresh()

func _observation(message:Dictionary) -> void:
	if not message.ok:
		actions.clear()
		if ticket in ["step","choose_reward"] and link.request({"op":"snapshot"}):
			ticket="snapshot"
		else:
			_offline(str(message.get("error",tr("Command rejected."))))
		return
	var s:Variant=message.get("snapshot")
	if not s is Dictionary or not s.has("stage_id") or not s.has("tiles") or not message.get("events") is Array or not message.get("legal") is Array:
		_offline(tr("Incompatible battle server."))
		return
	var previous:String=panel.phase()
	audio.cue_map = s.cues
	panel.observe(s,message.legal,message.events,ticket in ["new","choose_reward"])
	if previous=="reward" and panel.phase()=="playing":
		audio.cue("reward")
	if panel.phase()!="playing":
		actions.clear()
		elapsed=0
	ticket=""
	_send_restart()
	audio.mix(panel.muted,panel.paused or panel.phase()!="playing",not panel.fresh)

func _process(delta:float) -> void:
	if panel.paused or panel.fresh or panel.phase()!="playing" or not panel.offline.is_empty():
		elapsed=0
		return
	elapsed=minf(elapsed+delta,PERIOD*2)
	if link.pending or elapsed<PERIOD: return
	elapsed-=PERIOD
	var action:="wait"
	while not actions.is_empty():
		var input:=actions.pop_front() as Dictionary
		if input.id==panel.state.active.id and input.action in panel.legal:
			action=input.action
			break
	if link.request({"op":"step","action":action}):
		ticket="step"
		if action=="flip": audio.cue("flip")

func _input(event:InputEvent) -> void:
	for action in INPUTS:
		var repeatable:bool=action in ["move_left","move_right","soft_drop"]
		if event.is_action_pressed(action,repeatable):
			_choose(INPUTS[action])
			get_viewport().set_input_as_handled()
			return

func _choose(action:String) -> void:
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
			link.connect_local()
			_refresh()
		return
	if panel.state.is_empty(): return
	if action=="new" or action=="primary" and panel.phase() in ["won","lost"]:
		actions.clear()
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
					actions.clear()
					elapsed=0
					panel.paused=false
		return
	if panel.phase()!="playing": return
	if action=="primary" or action=="pause" and not panel.fresh or action=="hard_drop" and panel.fresh:
		panel.fresh=false
		panel.paused=not panel.paused
		actions.clear()
		elapsed=0
		_refresh()
	elif not panel.paused and action in panel.legal and actions.size()<3:
		actions.append({"id":panel.state.active.id,"action":action})

func _send_restart() -> void:
	if queued_new and link.request({"op":"new"}):
		ticket="new"
		queued_new=false
		panel.paused=false
		panel.fresh=false
		elapsed=0
		_refresh()
