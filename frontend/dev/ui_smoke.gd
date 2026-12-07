extends SceneTree
## Drive the shipped scene through its real transport. Each string steers one pair before locking.
const EDGE_INPUTS := [
	["LL","L","L","LL","L","L","L"],
	["LL","LL","L","L","L","L","LL","L","L"],
	["LL","L","R","L","RF","L","","RR","F"],
	["LL","L","R","L","RR","L","LL","LL","R","L","","RR","RRF","RRR","LL","","L","RR"]
]
const DEW_INPUTS := [
	["LL","L","L","LL","L","L","L"],
	["LL","L","LL","LF","R","LL","R","LL","LLF","RR","RRR",""],
	["LL","L","R","","L","R","L","LL","LL","L","","LL"],
	["LL","L","R","","L","LL","L","L","L","LL","L","L"]
]
var game = preload("res://main.tscn").instantiate()
var deadline := 0
var seen := {}
var failure := false
var cue_counts := {"warning":0,"defeat":0,"victory":0}
var tracking_route := false
var relic_cues := {}
var required_relic_cues := {}
var expected_windows := {}
var sounded_windows := {}

func _initialize() -> void:
	root.add_child(game)
	game.get_node("LocalRuntime").observed.connect(_record)
	deadline = Time.get_ticks_msec()+85000
	call_deferred("_play")

func _process(_delta: float) -> bool:
	if Time.get_ticks_msec()>deadline or not game.panel.offline.is_empty():
		_fail("Window did not reach the expected state: "+str(game.panel.state))
	return false

func _record(message: Dictionary) -> void:
	var s: Dictionary=message.get("snapshot",{})
	if tracking_route and s.get("phase")=="playing" and s.intent.in_pairs==1:
		expected_windows["%s:%d:%s" % [s.stage_id,s.placed,s.intent.id]]=true
	for e in message.get("events",[]):
		if e.type=="effect":
			seen[e.kind]=true
			if e.source in ["seam_ripper","dew_spindle"] and e.kind in ["charge","damage"]:
				var family: String="edge" if e.source=="seam_ripper" else "dew"
				required_relic_cues[family+("_bank" if e.kind=="charge" else "_spend")]=true
		if e.type=="clear" and e.wave>1:
			seen["cascade"]=true

func _key_event(code: Key, pressed: bool, os_repeat:=false) -> void:
	var event:=InputEventKey.new()
	event.keycode=code
	event.pressed=pressed
	event.echo=os_repeat
	Input.parse_input_event(event)
	Input.flush_buffered_events()

func _key(code: Key) -> void:
	_key_event(code,true)
	_key_event(code,false)

func _drain() -> void:
	while not game.actions.is_empty() or game.link.pending:
		await process_frame

func _input_checks() -> bool:
	# Begin just after resume; the previous design would wait for the next 100 ms slot.
	var sent_at:=Time.get_ticks_usec()
	_key(KEY_LEFT)
	var dispatch_us:=Time.get_ticks_usec()-sent_at
	if not game.link.pending or not game.actions.is_empty():
		_fail("First press did not send a step during the input event.")
		return false
	await _drain()
	if game.panel.state.active.x!=1:
		_fail("Server did not apply the immediate left press.")
		return false
	var rtts:Array[int]=[Time.get_ticks_usec()-sent_at]
	var frames:Array[int]=[]
	for i in 9:
		sent_at=Time.get_ticks_usec()
		await _act(KEY_RIGHT if i%2==0 else KEY_LEFT)
		rtts.append(Time.get_ticks_usec()-sent_at)
		if DisplayServer.get_name()!="headless":
			await RenderingServer.frame_post_draw
			frames.append(Time.get_ticks_usec()-sent_at)
	rtts.sort()
	if not frames.is_empty():
		frames.sort()
		print("First rendered frame after the authoritative reply: median %.1f ms from key press" % (frames[frames.size()/2]*.001))
	# Queue a lock behind horizontal input, then press keys that belong to the old pair.
	_key(KEY_LEFT)
	_key(KEY_SPACE)
	for i in 7:
		_key(KEY_RIGHT)
	if game.actions.size()>game.BUFFER_LIMIT:
		_fail("Movement queue exceeded its bound.")
		return false
	await _drain()
	if game.panel.state.placed!=1 or game.panel.state.active.x!=2:
		_fail("A buffered key moved or locked the following pair.")
		return false
	_key_event(KEY_LEFT,true)
	await _drain()
	_key_event(KEY_LEFT,true,true)
	if game.link.pending or not game.actions.is_empty() or game.panel.state.active.x!=1:
		_fail("OS key-repeat leaked into steering.")
		return false
	await create_timer(.30).timeout
	await _drain()
	if game.panel.state.active.x!=0:
		_fail("A held key did not repeat on the game clock.")
		return false
	_key_event(KEY_LEFT,false)
	await _act(KEY_RIGHT)
	await create_timer(.2).timeout
	if game.panel.state.active.x!=1:
		_fail("Steering continued after key release.")
		return false
	var began:=Time.get_ticks_usec()
	var tick:int=game.panel.state.tick
	while Time.get_ticks_usec()-began<550000:
		_key(KEY_LEFT)
		_key(KEY_RIGHT)
		await process_frame
	await _drain()
	var wall_seconds:float=(Time.get_ticks_usec()-began)*.000001
	var steps:int=game.panel.state.tick-tick
	if steps<1 or steps>ceili(wall_seconds/game.PERIOD)+1:
		_fail("Gravity consumed %d ticks during %.3f seconds of steering." % [steps,wall_seconds])
		return false
	print("Input: same-event dispatch %.2f ms; 10 local key-to-observation samples, median %.1f ms, max %.1f ms; %d gravity ticks during %.2fs of steering" % [dispatch_us*.001,rtts[5]*.001,rtts.back()*.001,steps,wall_seconds])
	return true

func _delayed_release(reverse: bool) -> bool:
	await _seed(1)
	await _drain()
	_key(KEY_P)
	_key(KEY_P)
	var start_x: int=game.panel.state.active.x
	# Hold back client polling so game repeats accumulate behind one real server request.
	game.link.set_process(false)
	_key_event(KEY_LEFT,true)
	await create_timer(.36).timeout
	var single_repeat: bool=game.actions.size()==1 and game.actions[0].repeat and game.actions[0].action=="left"
	if not reverse: _key_event(KEY_LEFT,false)
	var released_cleanly: bool=reverse or game.actions.is_empty()
	_key(KEY_RIGHT)
	_key_event(KEY_LEFT,false)
	var kept_tap: bool=game.actions.size()==1 and not game.actions[0].repeat and game.actions[0].action=="right"
	game.link.set_process(true)
	await _drain()
	if not single_repeat or not released_cleanly or not kept_tap or game.panel.state.active.x!=start_x:
		_fail("Delayed steering failed: reversal=%s, coalesced=%s, released=%s, tap=%s, x=%d (expected %d)" % [reverse,single_repeat,released_cleanly,kept_tap,game.panel.state.active.x,start_x])
		return false
	return true

func _cue(key: String) -> void:
	if key in cue_counts:
		cue_counts[key]+=1
	if tracking_route and key=="warning":
		var s:Dictionary=game.panel.state
		var stamp:="%s:%d:%s" % [s.stage_id,s.placed,s.intent.id]
		if sounded_windows.has(stamp) or s.phase!="playing" or s.intent.in_pairs!=1:
			_fail("Warning was late or repeated for "+stamp)
		sounded_windows[stamp]=true
	if key in ["edge_bank","edge_spend","dew_bank","dew_spend"]:
		relic_cues[key]=game.audio.get_node("Effects/"+key).stream!=null and game.panel.arena.get_node("%RelicStroke").visible
	if key in ["bank","parry"]:
		var actor: AnimatedSprite2D=game.panel.arena.get_node("%Hero")
		seen["ui_"+key]=actor.animation==StringName(key) and game.audio.get_node("Effects/"+key).stream!=null

func _catch_demo() -> bool:
	await _seed(6)
	var previous_warnings: int=cue_counts.warning
	# This public opening banks on the second lock, telegraphs on the third and parries on the fourth.
	var stage_inputs:=["LL","L","LL","LF"]
	for i in stage_inputs.size():
		for letter in stage_inputs[i]:
			await _act(KEY_LEFT if letter=="L" else KEY_UP)
		await _act(KEY_SPACE)
		if i==1:
			await create_timer(.85).timeout
			if not game.panel.state.catch_ready or not seen.get("ui_bank",false):
				_fail("A Fold corner did not reach the bank HUD, authored pose and cue.")
				return false
		elif i==2:
			if cue_counts.warning!=previous_warnings+1:
				_fail("Expected an immediate warning on the lock before the enemy attack.")
				return false
			_key(KEY_P)
			for query in 2:
				game.link.request({"op":"snapshot"})
				await _drain()
			await create_timer(.25).timeout
			_key(KEY_P)
			await create_timer(.4).timeout
			if cue_counts.warning!=previous_warnings+1:
				_fail("A neutral snapshot, wait or resume repeated the warning.")
				return false
			if game.panel.get_node("%Interrupt").text!=game.tr("PARRY_NOW") or game.panel.arena.get_node("%Enemy").animation!=&"tell":
				_fail("The due lock did not telegraph the paid parry.")
				return false
		elif i==3:
			await create_timer(.95).timeout
			if game.panel.state.catch_ready or not seen.get("ui_parry",false):
				_fail("The due Cut did not spend the bank and play the authored parry.")
				return false
	return true

func _finish_test(front:int) -> bool:
	var arena=game.panel.arena
	if not arena.ending() or game.panel.get_node("%RestStop").visible or cue_counts.defeat!=front+1:
		_fail("The winning hit failed to precede the reward/result screen.")
		return false
	# A selection or Enter made during the KO cannot cross into the following front.
	_key(KEY_1)
	_key(KEY_ENTER)
	game.link.request({"op":"snapshot"})
	await _drain()
	await create_timer(.30).timeout
	if not arena.ending() or arena.get_node("%Enemy").animation!=&"knockout" or arena.get_node("%Hero").animation!=&"win" or cue_counts.victory!=front+1:
		_fail("Expected the authored knockout, win pose and one delayed victory cadence.")
		return false
	while arena.ending(): await process_frame
	if not game.panel.get_node("%RestStop").visible or game.panel.state.battle!=front+1 or cue_counts.defeat!=front+1:
		_fail("Terminal observation replayed the KO or input leaked into a choice.")
		return false
	return true

func _cancel_test() -> bool:
	await _seed(4)
	for path in EDGE_INPUTS[0]:
		for k in path:
			await _act({"L":KEY_LEFT,"R":KEY_RIGHT,"F":KEY_UP}[k])
		await _act(KEY_SPACE)
	if not game.panel.arena.ending(): return false
	var start_jingles:int=cue_counts.victory
	_key(KEY_R)
	await _drain()
	await create_timer(.36).timeout
	if game.panel.phase()!="playing" or game.panel.arena.ending() or cue_counts.victory!=start_jingles:
		_fail("Restart left a previous front's victory cue active.")
		return false
	return true

func _seed(value:int) -> void:
	while game.link.pending:
		await process_frame
	game.link.request({"op":"new","seed":value})
	while game.link.pending:
		await process_frame

func _act(code:Key) -> void:
	while game.link.pending:
		await process_frame
	_key(code)
	while not game.actions.is_empty() or game.link.pending:
		await process_frame

func _play() -> void:
	while game.panel.state.is_empty():
		await process_frame
	if not game.panel.arena.pose_errors.is_empty() or not game.audio.score.stream:
		_fail("Release did not load its actor atlases or original score.")
		return
	game.panel.arena.cue.connect(_cue)
	await _seed(1)
	_key(KEY_ENTER)
	if not await _input_checks(): return
	if not await _delayed_release(false) or not await _delayed_release(true): return
	await _seed(1)
	var original_mute: bool = game.panel.muted
	_key(KEY_M)
	for bus in ["Music","Puzzle SFX","Combat SFX","Warning UI","Victory Jingle"]:
		if game.panel.muted==original_mute or AudioServer.is_bus_mute(AudioServer.get_bus_index(bus))!=game.panel.muted:
			_fail("Mute did not reach "+bus)
			return
	_key(KEY_M)
	_key(KEY_P)
	var held: int = game.panel.state.tick
	await create_timer(.32).timeout
	if game.panel.state.tick!=held:
		_fail("Simulation advanced while paused.")
		return
	_key(KEY_P)
	for i in 6:
		await _act(KEY_SPACE)
	if game.panel.phase()!="lost" or game.panel.end_reason!="entrance_blocked" or cue_counts.victory or cue_counts.defeat:
		_fail("Blocked seam did not end the journey.")
		return
	_key(KEY_ENTER)
	game.get_window().focus_exited.emit()
	while game.panel.phase()!="playing":
		await process_frame
	await create_timer(.19).timeout
	game.get_window().focus_entered.emit()
	if not game.panel.paused or game.panel.state.tick!=0:
		_fail("Restart resumed while focus was lost.")
		return
	_key(KEY_P)
	if not await _catch_demo(): return
	if not await _cancel_test(): return
	if not await _run_build(EDGE_INPUTS,["seam_ripper","crosscut","sun_patch"]): return
	if not await _run_build(DEW_INPUTS,["dew_spindle","rainstitch","rebind_fold"]): return
	if not await _deferred_option(): return
	for key in ["edge_bank","edge_spend","dew_bank","dew_spend"]:
		if not relic_cues.get(key,false):
			_fail("The two winning runs did not present "+key)
			return
	print("Pleatwake UI OK: mute, pause, loss, retry, four encounters with both upgraded relics, four relic cues, Thread Catch bank/parry, free interrupt, cascade, mouse/key deck edits and victory")
	# The deferred-choice test ends in a live front. Stop issuing waits before shutting down
	# audio, otherwise a late snapshot would start the looping score again.
	if game.panel.phase()=="playing" and not game.panel.paused: _key(KEY_P)
	await _drain()
	await create_timer(1.2).timeout
	game.audio.stop_all()
	await create_timer(.25).timeout
	quit()

func _deferred_option() -> bool:
	# Pass over both starters at the first camp, then take the fourth choice with its number key.
	var neutral: Array = [EDGE_INPUTS[0],["LL","L","L","R","","","L","L","LLF","R","RR","R","R","RRR","RRRF","LL","LL"]]
	await _seed(4)
	for front in neutral.size():
		for steer in neutral[front]:
			for k in steer: await _act({"L":KEY_LEFT,"R":KEY_RIGHT,"F":KEY_UP}[k])
			await _act(KEY_SPACE)
		while game.panel.arena.ending(): await process_frame
		var options: Array=game.panel.state.offers
		var index := options.find_custom(func(offer):return offer.id=="remove_entry") if front==0 else 3
		if game.panel.phase()!="reward" or index<0 or options.size()<=index:
			_fail("A deferred build could not reach a fourth visible choice.")
			return false
		await process_frame
		var button: Button=game.panel.offer_button(index)
		if not button.is_visible_in_tree() or not root.get_visible_rect().encloses(button.get_global_rect()):
			_fail("The fourth choice is clipped or cannot be selected.")
			return false
		var expected: Array=options[index].deck_after
		_key([KEY_1,KEY_2,KEY_3,KEY_4][index])
		while game.panel.phase()=="reward": await process_frame
		if game.panel.state.deck!=expected or game.panel.state.relics.size()!=front:
			_fail("The fourth key selected the wrong deck or relic.")
			return false
	return true

func _run_build(inputs:Array, choices:Array) -> bool:
	cue_counts.defeat=0
	cue_counts.victory=0
	expected_windows.clear()
	sounded_windows.clear()
	tracking_route=true
	await _seed(4)
	for battle_index in inputs.size():
		var placements: Array=inputs[battle_index]
		for placement in placements.size():
			for letter in placements[placement]:
				await _act({"L":KEY_LEFT,"R":KEY_RIGHT,"F":KEY_UP}[letter])
			if placement==placements.size()-1:
				await _drain()
				_key(KEY_SPACE)
				_key(KEY_LEFT)
				_key(KEY_UP)
				await _drain()
			else:
				await _act(KEY_SPACE)
			# First actual charge/spend of each family must reach its player-visible FX and sound.
			for key in required_relic_cues:
				if not relic_cues.get(key,false): await create_timer(1.1).timeout
				if not relic_cues.get(key,false):
					_fail("Missing rendered relic cue: "+str(key))
					return false
			if battle_index>0 and game.panel.phase()=="playing":
				var state:Dictionary=game.panel.state
				var readout:String=game.panel.get_node("%RelicCharge").text
				var owned:Dictionary=state.relics[0]
				var expected:String=game.tr("RELIC_BANKED" if state.edge_ready or state.dew_ready else "RELIC_EMPTY") % owned.bank
				if not game.panel.get_node("%RelicRack").is_visible_in_tree() or readout!=expected:
					_fail("Shown relic or reserve differs from the authoritative snapshot.")
					return false
		if not await _finish_test(battle_index): return false
		if battle_index<3:
			if game.panel.phase()!="reward" or game.panel.state.offers.is_empty():
				_fail("No deck edit after victory.")
				return false
			var chosen:String=choices[battle_index]
			var offers: Array = game.panel.state.offers
			var index := offers.find_custom(func(o): return o.id==chosen)
			if index<0:
				_fail("Missing deck edit.")
				return false
			var new_deck:Array=offers[index].deck_after
			var grant:Variant=offers[index].grant
			if grant!=null and game.panel.offer_button(index).get_node("%Description").text!=grant.description:
				_fail("The reward does not describe the granted effect.")
				return false
			if battle_index==0:
				var click := InputEventMouseButton.new()
				await process_frame
				click.button_index=MOUSE_BUTTON_LEFT
				click.position=game.panel.offer_button(index).get_global_rect().get_center()
				click.pressed=true
				root.push_input(click,true)
				click=click.duplicate()
				click.pressed=false
				root.push_input(click,true)
			else:
				_key([KEY_1,KEY_2,KEY_3,KEY_4][index])
			_key(KEY_LEFT)
			_key(KEY_SPACE)
			if battle_index==0:
				game.get_window().focus_exited.emit()
			while game.panel.phase()=="reward":
				await process_frame
			if game.panel.state.deck!=new_deck or game.panel.state.battle!=battle_index+2 or game.panel.state.catch_ready or game.panel.state.active.x!=2 or not game.actions.is_empty():
				_fail("Chosen pattern edit was not applied to the next corridor.")
				return false
			if grant!=null:
				var collected:bool=game.panel.state.relics.any(func(r): return r.id==grant.id)
				if not collected or game.panel.state.edge_ready or game.panel.state.dew_ready:
					_fail("Owned grant or initial reserve is wrong in the next encounter.")
					return false
			if battle_index==0:
				var arrival_tick:int=game.panel.state.tick
				await create_timer(.22).timeout
				game.get_window().focus_entered.emit()
				await create_timer(.13).timeout
				if not game.panel.paused or game.panel.state.tick!=arrival_tick:
					_fail("A reward reply or focus return silently resumed the next front.")
					return false
				_key(KEY_P)

	if game.panel.phase()!="won" or game.panel.state.summary.size()!=4:
		_fail("The final front did not resolve as a victory.")
		return false
	if not seen.has("prime") or not seen.has("parry") or not seen.has("cascade"):
		_fail("The journey did not exercise bank, purchased parry and cascade.")
		return false
	if expected_windows.is_empty() or expected_windows!=sounded_windows:
		_fail("Warning count did not match actual armed windows on the route.")
		return false
	print("Presentation: %d distinct due locks, %d enemy KOs, %d victory cadences; no jingle on loss or post-restart replay" % [sounded_windows.size(),cue_counts.defeat,cue_counts.victory])
	tracking_route=false
	return true

func _fail(message:String) -> void:
	if not failure:
		printerr(message)
		failure=true
		quit(1)
