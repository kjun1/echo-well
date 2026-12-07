extends Control
## Routes controls and native screens. A Rust checkpoint is opaque; only the runtime restores it.

const Disk=preload("res://journey/checkpoint.gd")
const Memory=preload("res://journey/run_memory.gd")
@onready var panel=$Cockpit
@onready var journey=$Journey
@onready var link=$LocalRuntime
@onready var audio=$Soundscape
const Preferences = preload("res://journey/preferences.gd")
const Profile = preload("res://journey/profile.gd")
var prefs := Preferences.new()
var profile := Profile.new()
var selected_run := ""
var terminal_saved := false
var memory=Memory.new()
var state:Dictionary={}
var engaged:=false
var menu:="title"
var history:Array[String]=[]
var message:=""
var online:=false
var waiting_handshake:=true
var preview_mode:=false
var exit_plan:=""
var save_due:=false
var after_save:Dictionary={}
var reconnecting:=false
var restoring:=false
var recovery:Array[Dictionary]=[]
var ticket:=""
var sent:Dictionary={}
var run_seed:int=-1
var actions:Array[Dictionary]=[]
var elapsed:=0.0
var held:={}
var last_was_wait:=false
var window_active:=true
var displayed:=""
const PERIOD := 0.1
const REPEAT_DELAY := 0.17
const REPEAT_INTERVAL := 0.065
const BUFFER_LIMIT := 3
const REPEATABLE := ["left", "right", "soft_drop"]
const INPUTS:={"move_left":"left","move_right":"right","flip":"flip","soft_drop":"soft_drop","hard_drop":"hard_drop","pause":"pause","mute":"mute","pick_1":"pick:0","pick_2":"pick:1","pick_3":"pick:2","pick_4":"pick:3"}


func _ready()->void:
	prefs.apply_audio(audio,panel)
	if not preview_mode: prefs.apply_window(get_window())
	if prefs.read_error != OK: message = "Could not read preferences: " + error_string(prefs.read_error)
	panel.fresh=false
	panel.command_requested.connect(_choose)
	panel.hold_changed.connect(_hold_input)
	panel.arena.cue.connect(audio.cue)
	panel.arena.finish_revealed.connect(_finished_pose)
	journey.action.connect(_journey_action)
	journey.preferences_changed.connect(_update_preferences)
	link.observed.connect(_observation)
	link.disconnected.connect(_offline)
	get_window().focus_exited.connect(_unfocus)
	get_window().focus_entered.connect(_focus_returned)
	if not preview_mode: get_tree().auto_accept_quit=false
	link.connect_local()
	_refresh()

func _notification(what:int)->void:
	if what==NOTIFICATION_WM_CLOSE_REQUEST and is_node_ready() and not preview_mode:
		_request_exit("quit")

func _send(req:Dictionary)->bool:
	if not link.request(req):return false
	ticket=str(req.op)
	sent=req.duplicate(true)
	return true

func _page()->String:
	if menu!="":return menu
	match str(state.get("phase","map")):
		"map":return "map"
		"rest","shop","event":return "visit"
		"won","lost":
			return "battle" if panel.arena.ending() else "results"
	return "battle"

func _context()->String:
	if not engaged:return "title"
	match str(state.get("phase","map")):
		"playing":
			var node := preload("res://journey/route_art.gd").location(state)
			return "boss" if node.get("kind") == "boss" else "battle"
		"reward":return "battle" if panel.arena.ending() else "camp"
		"won":return "battle" if panel.arena.ending() else "victory"
		"lost":return "defeat"
		_: return str(state.get("phase","map"))

func _refresh(force:=false)->void:
	var page:=_page()
	panel.visible=page=="battle"
	if page!=displayed or force:
		displayed=page
		journey.present(page,state,online,Disk.exists(),profile,prefs)
	panel.refresh_menu()
	journey.notice(message,not online and not waiting_handshake)
	audio.set_context(_context())
	audio.mix(panel.muted or not window_active,engaged and (menu!="" or panel.paused),true)

func _finished_pose()->void:
	_refresh(true)

func _update_preferences(section:String)->void:
	if section=="audio": prefs.apply_audio(audio,panel)
	elif section=="window": prefs.apply_window(get_window())
	elif section=="keys": panel.show_bindings()
	var error:=prefs.save()
	if error!=OK: message="Could not save preferences: "+error_string(error)
	_refresh()

func _toggle_mute()->void:
	prefs.muted=not prefs.muted
	_update_preferences("audio")
	if menu=="settings": journey.get_node("%Settings").get_node("%Mute").set_pressed_no_signal(prefs.muted)

func _focus_returned()->void:
	window_active=true
	_refresh()

func _unfocus()->void:
	window_active=false
	_clear_input()
	elapsed=0
	if engaged and menu=="" and state.get("phase") not in ["won","lost"]:
		_open("pause")
	else:_refresh()

func _offline(reason:String)->void:
	online=false
	waiting_handshake=false
	restoring=false
	exit_plan=""
	ticket=""
	sent={}
	_clear_input()
	elapsed=0
	panel.arena.cancel_ending()
	audio.cancel_cues()
	message=reason+" Reconnect to resume your last confirmed state."
	if engaged:
		menu="pause"
		history=[""]
		panel.paused=true
	_refresh(true)

func _open(id:String)->void:
	after_save.clear()
	if menu==id:return
	history.append(menu)
	menu=id
	panel.paused=true
	_clear_input()
	elapsed=0
	_refresh(true)

func _back()->void:
	if not online and engaged:
		_journey_action("reconnect","")
		return
	menu=history.pop_back() if not history.is_empty() else ("" if engaged else "title")
	panel.paused=menu!="" or not window_active
	elapsed=0
	message=""
	_refresh(true)

func _title()->void:
	after_save.clear()
	engaged=false
	menu="title"
	history.clear()
	exit_plan=""
	save_due=false
	panel.paused=true
	_clear_input()
	elapsed=0
	audio.cancel_cues()
	_refresh(true)

func _request_exit(destination:String)->void:
	if engaged and not preview_mode and state.get("phase") in ["won","lost"] and not terminal_saved:
		if not online:
			journey.ask("quit_anyway" if destination=="quit" else "title_anyway","","The runtime is offline. Leave with the last checkpoint on disk?")
			return
		save_due=true
		exit_plan=destination
		_request_save()
		return
	if preview_mode or not engaged or state.get("phase") in ["won","lost"]:
		if destination=="quit":get_tree().quit()
		else:_title()
		return
	if not online:
		if destination=="quit":
			journey.ask("quit_anyway","","Offline: quit with the last checkpoint that reached disk?")
		elif Disk.exists():
			journey.ask("title_anyway","","Return to the last checkpoint on disk? Newer moves in this interrupted session will be lost.")
		else:
			message="Reconnect to save this journey."
			_refresh(true)
		return
	after_save.clear()
	exit_plan=destination
	save_due=true
	panel.paused=true
	_clear_input()
	elapsed=0
	message="Saving journey…"
	_request_save()

func _request_save()->void:
	if save_due and not link.pending and online and not restoring and not preview_mode:
		_send({"op":"save"})

func _ack_save(data:Dictionary)->void:
	if not data.get("checkpoint") is String:
		_request_error("Invalid checkpoint response.");return
	var problem:Error=memory.accept_checkpoint(data.checkpoint)
	save_due=false
	var destination:=exit_plan
	exit_plan=""
	if state.get("phase") in ["won","lost"]:
		var record_error:=profile.record(memory.token,state)
		if record_error==OK:
			terminal_saved=true
			var clear_error:=Disk.clear()
			if clear_error!=OK: message="Could not clear the completed checkpoint: "+error_string(clear_error)
			problem=OK
		else:
			problem=record_error
			message="Could not record the voyage: "+error_string(problem)
	if problem!=OK:
		if state.get("phase") not in ["won","lost"]: message="Could not write the checkpoint: "+error_string(problem)+". The previous save is unchanged."
		if menu=="" and state.get("phase") not in ["won","lost"]:_open("pause")
		_refresh(true)
		if destination in ["title","quit"]:
			journey.ask("quit_anyway" if destination=="quit" else "title_anyway","",message+" Leave without saving?")
	elif destination=="quit":get_tree().quit()
	elif destination=="title":
		message="Voyage recorded." if terminal_saved else "Journey saved."
		_title()
	elif not after_save.is_empty() and window_active:
		var pending:=after_save
		after_save={}
		_send(pending)
	after_save={}
	_dispatch()

func _submit(req:Dictionary)->void:
	if not online:return
	if ticket=="save" and after_save.is_empty():
		after_save=req
	elif not link.pending:_send(req)

func _start(id:String)->void:
	if not online or link.pending:return
	message=""
	for kit in state.loadouts:
		if kit.id==id and profile.available(kit):
			var command:={"op":"new","loadout":id}
			if not selected_run.is_empty():command.run=selected_run
			_send(command)
			return

func _journey_action(id:String,value:String)->void:
	if id=="reconnect":
		if waiting_handshake:return
		reconnecting=engaged
		waiting_handshake=true
		message="Connecting…"
		link.connect_local()
		_refresh()
		return
	if exit_plan!="" or restoring:return
	match id:
		"new_journey":
			if online:_open("selection")
		"depart":
			selected_run=journey.get_node("%Loadouts").selected_run()
			if Disk.exists(): journey.ask("start",value,"Replace the existing checkpoint with this new journey?")
			else:_start(value)
		"start":_start(value)
		"continue":
			var payload:String=Disk.read()
			if not online:return
			if payload.is_empty():
				message="The checkpoint could not be read.";_refresh()
			else:_send({"op":"load","checkpoint":payload})
		"travel":
			_submit({"op":"choose_node","node":value})
		"visit":
			_submit({"op":"choose_visit","node":state.node_id,"choice":value})
		"records":_open("records")
		"repair_profile":
			if menu=="records" and profile.read_error!=OK:
				journey.ask("confirm_repair","","Back up the unreadable profile and start fresh voyage records? Your active checkpoint and settings will stay as they are.")
		"confirm_repair":
			if menu!="records" or engaged or profile.read_error==OK:return
			var error:=profile.recover()
			message=("Previous profile saved as "+profile.backup_path.get_file()+".") if error==OK else ("Could not recover the profile: "+error_string(error))
			_refresh(true)
		"discard":
			if menu=="records" and not engaged and Disk.exists(): journey.ask("erase_checkpoint","","Discard the active checkpoint? Completed voyages and unlocked kits will stay in your profile.")
		"erase_checkpoint":
			if menu!="records" or engaged:return
			var error:=Disk.clear()
			message="Checkpoint discarded." if error==OK else "Could not discard checkpoint: "+error_string(error)
			_refresh(true)
		"settings":_open("settings")
		"inspect":
			if engaged:_open("inspect")
		"pause":
			if engaged:_open("pause")
		"back":_back()
		"retry":
			if not terminal_saved:
				save_due=true
				_request_save()
			else:
				selected_run=state.run_id
				_start(str(state.loadout_id))
		"title":_request_exit("title")
		"title_anyway":_title()
		"save_title":_request_exit("title")
		"save_quit","quit":_request_exit("quit")
		"quit_anyway":get_tree().quit()

func _request_error(reason:String)->void:
	after_save.clear()
	message=reason
	exit_plan=""
	save_due=false
	_clear_input()
	if restoring:
		restoring=false
		offline_recovery_failed()
	elif engaged and menu=="" and state.get("phase")=="playing":
		_open("pause")
	_refresh(true)

func offline_recovery_failed()->void:
	online=false
	menu="pause"
	history=[""]
	panel.paused=true
	message+=". Your checkpoint is unchanged."

func _observation(data:Dictionary)->void:
	var op:=ticket
	var command:=sent
	ticket=""
	sent={}
	if not data.get("ok",false):
		_request_error(str(data.get("error","Request rejected.")));return
	if op=="save":
		_ack_save(data);return
	var s:Variant=data.get("snapshot")
	if data.get("version") != "pleatwake/3" or not s is Dictionary or not s.has("map_nodes") or not s.has("loadouts"):
		_offline("Incompatible campaign server.");return
	online=true
	if waiting_handshake:
		waiting_handshake=false
		if reconnecting and engaged:
			reconnecting=false
			recovery=memory.tail.duplicate(true)
			var origin:Dictionary=memory.restore_command()
			if not origin.is_empty():
				restoring=true
				_send(origin)
				return
		if preview_mode:
			engaged=true;menu="";panel.fresh=false
		else:
			state=s
			message=""
			_refresh(true)
			return
	if restoring:
		if not recovery.is_empty():
			_send(recovery.pop_front());return
		restoring=false
		message="Connection restored. Your last confirmed position is paused."
		menu="pause";history=[""];panel.paused=true
		op="recovered"
	var old:=state
	var previous:=str(old.get("phase",""))
	var new_run:=op in ["new","load"]
	if new_run:
		memory.begin(s,int(data.seed),str(Disk.slot().get("voyage","")) if op=="load" else "")
		terminal_saved=false
		if op=="load":memory.checkpoint=command.checkpoint
		engaged=true
		menu="";history.clear();message="";exit_plan=""
		panel.paused=not window_active
		if op=="load" and s.phase=="playing" or not window_active:
			menu="pause";history=[""];panel.paused=true
		audio.cancel_cues()
	elif engaged and op in ["choose_node","choose_reward","choose_visit","step"] and not preview_mode:
		memory.tail.append(command)
	state=s
	run_seed=int(data.seed)
	panel.fresh=false
	audio.cue_map=s.cues
	var in_well:bool=s.phase in ["playing","reward","won","lost"]
	if in_well:
		var reset:bool=new_run or op in ["choose_node","recovered"] or panel.state.is_empty()
		panel.observe(s,data.legal,data.events,reset,op=="recovered")
	elif not panel.state.is_empty():
		panel.arena.cancel_ending()
		panel.state={}
		panel.legal=[]
	if s.phase!="playing" or old.get("active")==null or s.get("active")==null or old.active.id!=s.active.id or new_run:
		_clear_input()
	if op=="choose_reward":
		audio.leave_camp()
		audio.cue("reward")
	if s.phase!="playing":elapsed=0
	if engaged and not preview_mode:
		if s.phase in ["won","lost"]:
			save_due=not terminal_saved
		elif new_run or op in ["choose_node","choose_visit","choose_reward","recovered"] or memory.tail.size()>=36 or data.events.any(func(e):return e.type=="locked"):
			save_due=true
	_refresh(new_run or op in ["choose_node","choose_visit","choose_reward","recovered"] or previous!=s.phase)
	_request_save()
	_dispatch()
func _clear_input() -> void:
	actions.clear()
	held.clear()

func _playing() -> bool:
	return window_active and engaged and menu=="" and not restoring and exit_plan=="" and panel.phase()=="playing" and link.active and not panel.paused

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
	if not _playing() or ticket in ["new","load","choose_reward","snapshot"] or panel.state.active==null:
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
	if not _playing() or link.pending or ticket!="":
		return
	while not actions.is_empty() and (actions.front().id!=panel.state.active.id or actions.front().action not in panel.legal):
		actions.pop_front()
	var due := elapsed>=PERIOD
	if actions.is_empty() and not due:
		return
	# Alternate turns when a slow link has both gravity and a player command waiting.
	var wait_turn := due and (actions.is_empty() or not last_was_wait)
	var action := "wait" if wait_turn else str(actions.pop_front().action)
	if _send({"op":"step","action":action}):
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

func _input(event:InputEvent)->void:
	if event is InputEventKey and event.echo:
		if not journey.visible:get_viewport().set_input_as_handled()
		return
	if not window_active or journey.confirm.visible:return
	if menu=="settings" and journey.get_node("%Settings").capture_input(event):
		get_viewport().set_input_as_handled()
		return
	if event.is_action_pressed("mute"):
		_toggle_mute()
		get_viewport().set_input_as_handled();return
	if journey.visible:
		if journey.shortcut(event):get_viewport().set_input_as_handled()
		return
	if event is InputEventKey and event.pressed and event.keycode==KEY_B:
		_journey_action("inspect","");get_viewport().set_input_as_handled();return
	if event is InputEventJoypadButton and state.get("phase")=="reward" and not panel.arena.ending():
		if event.button_index==JOY_BUTTON_START and event.pressed: _choose("pause")
		elif not state.offers.is_empty() and get_viewport().gui_get_focus_owner()==null: panel.offer_button(0).grab_focus()
		if event.button_index==JOY_BUTTON_START: get_viewport().set_input_as_handled()
		return
	for binding in INPUTS:
		if state.get("phase") == "reward" and INPUTS[binding] in ["left","right","flip","soft_drop","hard_drop"]:
			continue  # Keep native focus navigation and confirmation available at camp.
		if event.is_action_pressed(binding):
			var action:String=INPUTS[binding]
			if action in REPEATABLE:_hold_input(action,true)
			else:_choose(action)
			get_viewport().set_input_as_handled();return
		if INPUTS[binding] in REPEATABLE and event.is_action_released(binding):
			_hold_input(INPUTS[binding],false)
			get_viewport().set_input_as_handled();return

func _choose(action:String)->void:
	if not window_active or not engaged or menu!="" or restoring or exit_plan!="":return
	if action=="mute":
		_toggle_mute();return
	if panel.arena.ending():return
	if action=="inspect":_open("inspect");return
	if action=="pause":_open("pause");return
	if state.phase=="reward" and action.begins_with("pick:"):
		var i:=int(action.trim_prefix("pick:"))
		if online and i>=0 and i<state.offers.size():
			_submit({"op":"choose_reward","reward":state.offers[i].id,"battle":int(state.battle)})
			_clear_input()
			elapsed=0
		return
	if panel.phase()=="playing" and action in ["left","right","flip","soft_drop","hard_drop"]:
		_queue_action(action)
		_dispatch()
