extends SceneTree
## Exercise the normal title, two authored loadouts, map branches and their consequences.
## Only the opening seed is fixed through the same protocol that the playable client uses.
const WINS := {
	"neri":[{"node":"shoal","camp":"seam_ripper","pairs":["LL","L","L","LL","L","L","","R","RR","RRR","","R","L"]},
	{"node":"mending_loft","visit":"patch_cloak"},
	{"node":"signal_kite","visit":"salvage_spool"},
	{"node":"reef","camp":"crosscut","pairs":["LL","L","LF","L","L","LL"]},
	{"node":"thread_market","visit":"buy_razor"},
	{"node":"mantle_front","pairs":["LL","L","R","LLF","RR","RR","LL","L","L"]}],
	"lio":[{"node":"lee_outfitters","visit":"hone_at_loom"},
	{"node":"flock_watch","camp":"seam_ripper","pairs":["","","L","","F",""]},
	{"node":"second_watch","camp":"rainstitch","pairs":["","","","RF","R","","L"]},
	{"node":"ferry_crossing","visit":"trade_spindle"},
	{"node":"mantle_front","pairs":["","L","","","","","R","L"]}]
}
const NUMBER_KEYS := [KEY_1,KEY_2,KEY_3,KEY_4]
const DISK=preload("res://journey/checkpoint.gd")
var game=preload("res://main.tscn").instantiate()
var deadline:=0
var seen:Dictionary={}
var failed:=false
var captures:PackedStringArray=[]

func _initialize()->void:
	if OS.get_environment("PLEATWAKE_TEST_PROFILE")!="1" or OS.get_environment("XDG_DATA_HOME").is_empty() or DISK.exists():
		printerr("Use just scene-check with its fresh, isolated test profile.")
		quit(2)
		return
	root.add_child(game)
	game.get_node("LocalRuntime").observed.connect(_record)
	deadline=Time.get_ticks_msec()+85000
	call_deferred("_play")

func _process(_delta:float)->bool:
	if deadline>0 and Time.get_ticks_msec()>deadline:
		_fail("Timed out at %s / %s, ticket %s" % [game.menu,game.state.get("phase",""),game.ticket])
	return false

func _fail(reason:String)->void:
	if failed:return
	failed=true
	printerr(reason)
	quit(1)

func _record(data:Dictionary)->void:
	for e in data.get("events",[]):
		if e.type=="effect":seen[e.source]=true
		elif e.type=="clear" and e.wave>1:seen["cascade"]=true

func _key(code:Key)->void:
	var e:=InputEventKey.new()
	e.keycode=code
	e.pressed=true
	Input.parse_input_event(e)
	Input.flush_buffered_events()
	e=e.duplicate()
	e.pressed=false
	Input.parse_input_event(e)
	Input.flush_buffered_events()

func _pad(code:JoyButton)->void:
	for pressed in [true,false]:
		var event:=InputEventJoypadButton.new()
		event.button_index=code
		event.pressed=pressed
		Input.parse_input_event(event)
		Input.flush_buffered_events()

func _click(button:Button)->void:
	await process_frame
	var e:=InputEventMouseButton.new()
	e.button_index=MOUSE_BUTTON_LEFT
	e.position=button.get_global_rect().get_center()
	e.pressed=true
	root.push_input(e,true)
	e=e.duplicate()
	e.pressed=false
	root.push_input(e,true)

func _drain()->void:
	while game.link.pending or not game.actions.is_empty() or game.ticket!="" or game.save_due:await process_frame

func _refresh_seed(seed_value:int, expedition:="migration")->void:
	await _drain()
	game._send({"op":"new","loadout":game.state.loadout_id,"seed":seed_value,"run":expedition})
	await _drain()

func _begin(who:String,seed_value:int)->bool:
	_key(KEY_N)
	if game.menu!="selection":_fail("New journey did not open the crew picker.");return false
	var picker=game.journey.get_node("%Loadouts")
	var index:int=picker.options.find_custom(func(l):return l.id==who)
	var chart := "lee_passage" if who == "lio" else "migration"
	picker.get_node("%Chart").select(picker.runs.find_custom(func(r):return r.id==chart)+1)
	if index<0:_fail("Crew missing: "+who);return false
	_key(NUMBER_KEYS[index])
	_key(KEY_ENTER)
	await _drain()
	if game.state.phase!="map" or game.state.loadout_id!=who or not game.engaged:
		_fail("Crew selection did not start the correct journey.");return false
	await _refresh_seed(seed_value, chart)
	return true

func _travel(id:String,mouse:=false)->bool:
	await _drain()
	if game._page()!="map":_fail("Expected the chart before "+id);return false
	var page=game.journey.get_node("%Map")
	var index:int=page.open.find_custom(func(n):return n.id==id)
	if index<0:_fail("Unreachable next stop "+id);return false
	if mouse:
		await _click(page.get_node("%Graph").buttons[id])
		await _click(page.get_node("%Travel"))
	else:
		_key(NUMBER_KEYS[index])
		_key(KEY_ENTER)
	await _drain()
	if game.state.node_id!=id or game.state.phase=="map":
		_fail("Map selection failed: "+id);return false
	return true

func _act(code:Key)->void:
	await _drain()
	_key(code)
	await _drain()

func _visit(choice_id:String)->bool:
	var before:Dictionary=game.state
	var options:Array=before.visit_choices
	var index:int=options.find_custom(func(c):return c.id==choice_id)
	if index<0 or not options[index].enabled:_fail("Expected enabled service "+choice_id);return false
	for i in options.size():
		var button:Button=game.journey.get_node("%Visit").screen.get_node("%Choices").get_child(i)
		if button.disabled==options[i].enabled:_fail("Service button differs from runtime eligibility.");return false
	_key(NUMBER_KEYS[index])
	await _drain()
	var c:Dictionary=options[index]
	var shopping:bool=before.phase=="shop" and not c.exit
	if game.state.phase!=("shop" if shopping else "map") or game.state.coins!=before.coins-c.cost+c.coins or game.state.hp!=before.hp-c.hp_cost+c.heal:
		_fail("Service did not grant its displayed HP and money: "+choice_id);return false
	if c.offer!=null and game.state.deck!=c.offer.deck_after:_fail("Purchased deck did not match the offered edit.");return false
	if not c.exit and game.state.visit_log.back().choice!=choice_id:_fail("Missing visit receipt.");return false
	if shopping:
		var sold:Dictionary=game.state.visit_choices[index]
		if not sold.purchased or sold.enabled:_fail("Sold items became available twice.");return false
		return await _visit("leave_market")
	return true

func _fight(node:Dictionary)->bool:
	for steering in node.pairs:
		for key in steering:
			await _act({"L":KEY_LEFT,"R":KEY_RIGHT,"F":KEY_UP}[key])
		await _act(KEY_SPACE)
	await _drain()
	if not game.panel.arena.ending():_fail("The defeating lock did not start a knockout.");return false
	_key(KEY_1)
	while game.panel.arena.ending():await process_frame
	if node.has("camp"):
		if game._page()!="battle" or game.state.phase!="reward":_fail("Missing reward choice after victory.");return false
		var options:Array=game.state.offers
		var index:int=options.find_custom(func(o):return o.id==node.camp)
		if index<0:_fail("Missing reward "+str(node.camp));return false
		var chosen:Dictionary=options[index]
		await _click(game.panel.offer_button(index))
		await _drain()
		if game._page()!="map" or game.state.deck!=chosen.deck_after:
			_fail("Camp did not return to the chart with the chosen edit.");return false
	return true

func _run_route(who:String,seed_value:int)->bool:
	if not await _begin(who,seed_value):return false
	for node in WINS[who]:
		if not await _travel(node.node,node.node=="shoal"):return false
		if node.has("visit"):
			if not await _visit(node.visit):return false
		else:
			if not await _fight(node):return false
	if game._page()!="results" or game.state.phase!="won" or DISK.exists() or game.profile.last_result().is_empty():
		_fail("Victory did not become a completed journey.");return false
	print("%s won: %s, %d HP, %d coins" % [who,game.state.summary,game.state.hp,game.state.coins])
	game.journey.get_node("%Results").get_node("%Title").grab_focus()
	_key(KEY_ENTER)
	if game.menu!="title":_fail("Enter did not activate the focused result button.");return false
	return true

func _save_resume()->bool:
	# An acknowledged partial move is newer than the last settlement checkpoint.
	await _act(KEY_LEFT)
	await _drain()
	var confirmed:Dictionary=game.state.duplicate(true)
	# Disconnect after sending another command but before reading its acknowledgement.
	game.link.set_process(false)
	_key(KEY_RIGHT)
	game.link.socket.close()
	game.link.set_process(true)
	while game.online:await process_frame
	confirmed=game.state.duplicate(true)
	game._journey_action("reconnect","")
	while not game.online or game.restoring or game.waiting_handshake:await process_frame
	await _drain()
	if game.menu!="pause" or game.state!=confirmed:_fail("Reconnect lost or duplicated confirmed input.");return false
	_key(KEY_B)
	if game.menu!="inspect":_fail("Build inspection is missing from pause.");return false
	_key(KEY_ESCAPE)
	_key(KEY_S)
	await _drain()
	if game.menu!="title" or not DISK.exists():_fail("Save and title did not write a checkpoint.");return false
	var saved:String=DISK.read()
	if DISK.write("incompatible-test-record")!=OK:_fail("Cannot stage isolated invalid checkpoint.");return false
	_key(KEY_C)
	await _drain()
	if game.menu!="title" or DISK.read()!="incompatible-test-record":_fail("Invalid Continue destroyed or accepted the file.");return false
	if DISK.write(saved)!=OK:_fail("Could not restore test checkpoint.");return false
	_key(KEY_C)
	await _drain()
	if game.menu!="pause" or game.state!=confirmed:_fail("Continue did not restore exact mid-fight state.");return false
	var tick:int=game.state.tick
	await create_timer(.26).timeout
	if game.state.tick!=tick:_fail("Restored battle advanced while paused.");return false
	_key(KEY_ENTER)
	return true

func _play()->void:
	while not game.online:await process_frame
	if game._page()!="title" or game.engaged:_fail("Boot did not land on the title.");return
	_key(KEY_O)
	if game.menu!="settings":_fail("Settings not reachable on title.");return
	var settings=game.journey.get_node("%Settings")
	settings.get_node("%Music").value=-12
	settings.get_node("%Master").value=-4
	settings.key_buttons["hard_drop"].pressed.emit()
	_key(KEY_J)
	var saved_prefs=game.Preferences.new()
	if saved_prefs.master!=-4 or saved_prefs.music!=-12 or saved_prefs.key_label("hard_drop")!="J":
		_fail("Settings were not restored from disk.");return
	settings.get_node("%Reset").pressed.emit()
	if not InputMap.action_get_events("hard_drop").any(func(e):return e is InputEventJoypadButton):_fail("Reset lost gamepad mapping.");return
	_key(KEY_M)
	if game.prefs.music!=-12 or not AudioServer.is_bus_mute(AudioServer.get_bus_index("Music")):_fail("Settings did not reach native audio buses.");return
	_key(KEY_M)
	_key(KEY_ESCAPE)
	if not await _begin("neri",1):return
	var locked:Dictionary=game.state.loadouts.filter(func(kit):return kit.unlock_after_runs>0).front()
	if game.profile.available(locked):_fail("Progression kit was already unlocked.");return
	var new_hero:Dictionary=locked.duplicate()
	new_hero.hero_id="test_crew"
	new_hero.unlock_after_runs=0
	new_hero.hero_unlock_after_runs=1
	if game.profile.available(new_hero):_fail("Unlocked kit bypassed its crew requirement.");return
	_pad(JOY_BUTTON_A)
	await _drain()
	if game.state.node_id!="shoal":_fail("Controller could not select and enter the opening fight.");return
	_pad(JOY_BUTTON_START)
	if game.menu!="pause":_fail("Controller could not pause the battle.");return
	_pad(JOY_BUTTON_B)
	if game.menu!="":_fail("Controller could not resume.");return
	if not await _save_resume():return
	await _refresh_seed(1)
	if not await _travel("shoal"):return
	for i in 6:await _act(KEY_SPACE)
	if game._page()!="results" or game.state.phase!="lost":_fail("Entrance loss did not reach the results screen.");return
	var restored=game.Profile.new()
	if restored.voyages.size()!=1 or not restored.available(locked) or locked.id not in restored.kits or not restored.available(new_hero):
		_fail("Completed run did not persist its history and kit unlock.");return
	_key(KEY_ENTER)
	await _drain()
	if game.state.phase!="map" or game.state.coins!=2 or not game.state.summary.is_empty():_fail("Retry did not reset the journey.");return
	# A real close/title intent while a terminal response is pending must not wedge exit_plan.
	await _refresh_seed(1)
	if not await _travel("shoal"):return
	for i in 5:await _act(KEY_SPACE)
	_key(KEY_SPACE)
	game._request_exit("title")
	await _drain()
	if game.exit_plan!="" or game.menu!="title":_fail("Terminal input stranded a pending save-and-title.");return
	if not await _run_route("neri",3):return
	if not await _run_route("lio",0):return
	if not await _second_chart(locked.id):return
	if not seen.has("first_shear") or not seen.has("dew_spindle") or not seen.has("seam_ripper"):
		_fail("Expected both crew and build effects through the public interface.");return
	print("Pleatwake UI OK: title, loadouts, branch travel, battle, camp, rest, event, shop, inspection, settings, exact reconnect and Continue, loss, retry and two boss victories")
	game.audio.stop_all()
	await create_timer(.25).timeout
	quit()

func _second_chart(loadout_id:String)->bool:
	await process_frame
	_pad(JOY_BUTTON_A)
	await process_frame
	if game.menu!="selection":_fail("Gamepad confirm did not open crew selection.");return false
	var picker=game.journey.get_node("%Loadouts")
	picker.select(picker.options.find_custom(func(l):return l.id==loadout_id))
	picker.get_node("%Chart").select(picker.runs.find_custom(func(r):return r.id=="lee_passage")+1)
	_key(KEY_ENTER)
	await _drain()
	if game.state.run_id!="lee_passage" or game.state.loadout_id!=loadout_id:_fail("Could not launch unlocked kit on second chart.");return false
	_pad(JOY_BUTTON_A)
	await _drain()
	if game.state.phase!="shop":_fail("Alternate chart did not open at the outfitter.");return false
	_pad(JOY_BUTTON_START)
	_key(KEY_S)
	await _drain()
	await _click(game.journey.get_node("%Title").get_node("%Records"))
	if game.menu!="records" or game.journey.get_node("%Records").get_node("%Log").text.is_empty():_fail("Profile history not displayed.");return false
	var checkpoint:String=DISK.read()
	await _click(game.journey.get_node("%Records").get_node("%Discard"))
	if not game.journey.confirm.visible:_fail("Missing discard confirmation.");return false
	game.journey.confirm.confirmed.emit()
	game.journey.confirm.hide()
	if DISK.exists() or game.profile.voyages.size()<4:_fail("Discard damaged history or did not remove the checkpoint.");return false
	return await _profile_recovery(checkpoint)

func _profile_recovery(checkpoint:String)->bool:
	if DISK.write(checkpoint)!=OK:_fail("Could not prepare a checkpoint for profile recovery.");return false
	var prefs:=FileAccess.get_file_as_string(game.Preferences.PATH)
	var row:Dictionary=game.profile.voyages[0].duplicate()
	row.fronts="unknown"
	var damaged:=JSON.stringify({"version":1,"voyages":[row],"crews":["neri"],"kits":["neri"]})
	if DISK.replace_file(game.Profile.PATH,damaged)!=OK:_fail("Could not stage damaged profile.");return false
	game.profile=game.Profile.new()
	game._refresh(true)
	var repair:Button=game.journey.get_node("%Records").get_node("%Repair")
	if not repair.visible:_fail("Malformed voyage was accepted.");return false
	await _click(repair)
	if not game.journey.confirm.visible or FileAccess.get_file_as_string(game.Profile.PATH)!=damaged:
		_fail("Profile reset skipped confirmation.");return false
	game.journey.confirm.confirmed.emit()
	game.journey.confirm.hide()
	var reloaded=game.Profile.new()
	if reloaded.read_error!=OK or not reloaded.voyages.is_empty() or FileAccess.get_file_as_string(game.profile.backup_path)!=damaged:
		_fail("Could not recover the profile with an intact original backup.");return false
	if DISK.read()!=checkpoint or prefs!=FileAccess.get_file_as_string(game.Preferences.PATH):
		_fail("Profile recovery damaged the active checkpoint or settings.");return false
	return true
