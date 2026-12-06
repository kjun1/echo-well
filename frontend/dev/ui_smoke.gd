extends SceneTree
## Drive the shipped scene through its real transport. Each string steers one pair before locking.
const ROUTE_INPUTS := [
	["LL","LL","LL","LL","LLF","L","R",""],
	["LL","L","L","LL","R","LL","LL","LL","L","","LL"],
	["LL","L","R","LLF","","LL"],
	["LL","L","LL","LL","LL","LL","R","L","LL","RF","","LL","L","LL","LL","LL"]
]
var game = preload("res://main.tscn").instantiate()
var deadline := 0
var seen := {}
var failure := false

func _initialize() -> void:
	root.add_child(game)
	game.get_node("LocalRuntime").observed.connect(_record)
	deadline = Time.get_ticks_msec()+55000
	call_deferred("_play")

func _process(_delta: float) -> bool:
	if Time.get_ticks_msec()>deadline or not game.panel.offline.is_empty():
		_fail("Window did not reach the expected state: "+str(game.panel.state))
	return false

func _record(message: Dictionary) -> void:
	for e in message.get("events",[]):
		if e.type=="effect":
			seen[e.kind]=true
		if e.type=="clear" and e.wave>1:
			seen["cascade"]=true

func _key(code: Key) -> void:
	var e := InputEventKey.new()
	e.keycode=code
	e.pressed=true
	Input.parse_input_event(e)
	Input.flush_buffered_events()
	e=e.duplicate()
	e.pressed=false
	Input.parse_input_event(e)
	Input.flush_buffered_events()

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
	await _seed(1)
	_key(KEY_ENTER)
	var original_mute: bool = game.panel.muted
	_key(KEY_M)
	if game.panel.muted==original_mute or AudioServer.is_bus_mute(AudioServer.get_bus_index("Music"))!=game.panel.muted:
		_fail("Mute did not reach the score player.")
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
	if game.panel.phase()!="lost" or game.panel.end_reason!="entrance_blocked":
		_fail("Blocked seam did not end the journey.")
		return
	_key(KEY_ENTER)
	while game.panel.phase()!="playing":
		await process_frame
	await _seed(80)
	for battle_index in ROUTE_INPUTS.size():
		for steering in ROUTE_INPUTS[battle_index]:
			for letter in steering:
				await _act({"L":KEY_LEFT,"R":KEY_RIGHT,"F":KEY_UP}[letter])
			await _act(KEY_SPACE)
		if battle_index<3:
			if game.panel.phase()!="reward" or game.panel.state.offers.is_empty():
				_fail("No deck edit after victory.")
				return
			var chosen: String = ["add_cut","rebind_fold","sun_patch"][battle_index]
			var offers: Array = game.panel.state.offers
			var index := offers.find_custom(func(o): return o.id==chosen)
			if index<0:
				_fail("Missing deck edit.")
				return
			var new_deck: Array = offers[index].deck_after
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
				_key([KEY_1,KEY_2,KEY_3][index])
			while game.panel.phase()=="reward":
				await process_frame
			if game.panel.state.deck!=new_deck or game.panel.state.battle!=battle_index+2:
				_fail("Chosen pattern edit was not applied to the next corridor.")
				return
	if game.panel.phase()!="won" or game.panel.state.summary.size()!=4:
		_fail("The final front did not resolve as a victory.")
		return
	if not seen.has("interrupt") or not seen.has("cascade") or not seen.has("damage"):
		_fail("The journey never exercised interrupt, cascade and damage cues.")
		return
	print("Pleatwake UI OK: mute, pause, loss, retry, four encounters, HP, interrupt, cascade, mouse/key deck edits and victory")
	await create_timer(1.2).timeout
	game.audio.stop_all()
	await create_timer(.25).timeout
	quit()

func _fail(message:String) -> void:
	if not failure:
		printerr(message)
		failure=true
		quit(1)
