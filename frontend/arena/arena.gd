extends Control

const RELIC_ART = preload("res://ui/relic_art.gd")

signal cue(key: String)
signal finish_revealed
var pending: Array[Dictionary] = []
var caption_tween: Tween
var popup_tween: Tween
var stitch_tween: Tween
var accent_playing := false
var state := {}
var ability_names: Dictionary = {}
var pose_errors: Array[String] = []
var warned_lock := ""
var terminal_seen := false

func ending() -> bool:
	return %Finish.running

func cancel_ending() -> void:
	%Finish.cancel()
	pending.clear()
	%Cadence.stop()
	%Slash.hide()
	%Popup.hide()
	%RelicStroke.clear()
	_hide_stitches()


func reset(next: Dictionary) -> void:
	cancel_ending()
	warned_lock=""
	terminal_seen=false
	ability_names.clear()
	for ability in next.abilities:
		ability_names[ability.id] = ability.name
	if popup_tween: popup_tween.kill()
	if caption_tween: caption_tween.kill()
	%Sky.stage_key=str(next.stage_id)
	if not %Hero.equip(next.hero_actor,Color(str(next.hero_tint))) or not %Enemy.equip(next.enemy_actor,Color(str(next.enemy_tint))):
		pose_errors.append("Missing rig for %s" % next.enemy_id)
	%Hero.terminal=false
	%Enemy.terminal=false
	%Hero.play("idle")
	%Enemy.play("idle")
	%CaptionBar.hide()
	%Popup.hide()
	%Slash.hide()
	_hide_stitches()
	accent_playing=false

func observe(s: Dictionary, events: Array, reset_view: bool, reconnecting:=false) -> void:
	var previous := state
	var key:="%s:%d:%s" % [s.stage_id,s.placed,s.intent.id]
	# A reconnect can redisplay the very same open decision, even from a fresh socket.
	var carry_warning:bool=reconnecting and warned_lock==key and not previous.is_empty() and previous.phase=="playing" and previous.intent.in_pairs==1 and previous.placed==s.placed
	var intent := str(previous.get("intent",{}).get("name","Attack"))
	if reset_view or previous.is_empty() or s.stage_id!=previous.stage_id:
		reset(s)
	state=s
	var final_hit := {}
	var battle_end := {}
	for event in events:
		if event.type=="effect" and event.kind=="damage" and event.target=="enemy":
			final_hit=event
		elif event.type=="battle_end":
			battle_end=event
	if not battle_end.is_empty():
		if terminal_seen: return
		terminal_seen=true
		cancel_ending()
		if caption_tween: caption_tween.kill()
		if popup_tween: popup_tween.kill()
		if battle_end.won:
			var source:=str(final_hit.get("source",""))
			var relic:=RELIC_ART.source(s.relics,source)
			var pose:="attack"
			var caption_name:=source.capitalize()
			for tile in s.tiles:
				if tile.id==source: caption_name=tile.name
			if not relic.is_empty():
				_relic_effect(final_hit,relic)
				pose=RELIC_ART.pose(relic.style,false)
				caption_name=relic.name
			elif ability_names.has(source):
				pose="technique"
				caption_name=ability_names[source]
			%Finish.start(final_hit,s.enemy,pose,caption_name)
			return
	# Opening a terminal snapshot (e.g. a reward preview) must not reconstruct a kill or replay music.
	if s.phase!="playing" and battle_end.is_empty():
		if not terminal_seen:
			terminal_seen=true
			%Hero.act("lose" if s.phase=="lost" else "win",true)
			%Enemy.act("win" if s.phase=="lost" else "knockout",true)
			%EnemyMotion.modulate.a=1.0 if s.phase=="lost" else 0.0
		return
	var is_due:bool=s.phase=="playing" and s.intent.in_pairs==1
	if carry_warning and is_due: warned_lock=key
	var new_warning:=is_due and key!=warned_lock
	if new_warning:
		warned_lock=key
		cue.emit("warning")
	for event in events:
		match event.type:
			"locked":
				cue.emit("lock")
				pending = pending.filter(func(c): return c.type=="cascade" or c.get("kind") in ["prime","parry","interrupt","charge"] or not RELIC_ART.source(s.relics,c.get("source","")).is_empty())
				if not accent_playing: %Cadence.stop()
			"clear":
				if int(event.wave)>1:
					pending.append({"type":"cascade","wave":int(event.wave)})
			"battle_end", "effect":
				var e: Dictionary=event.duplicate()
				if e.get("source")=="intent": e["cause"]=intent
				elif ability_names.has(e.get("source")): e["cause"]=ability_names[e.source]
				pending.append(e)
	if not is_due and %Enemy.animation==&"tell":
		%Enemy.act("idle")
	if %Cadence.is_stopped():
		_present()
	# The signal and first pose belong to the new decision, not to an old effect queue.
	if (new_warning or (carry_warning and is_due)) and %Enemy.sprite_frames.has_animation("tell"):
		%Enemy.act("tell",true)
		if not pending.is_empty():
			pending.append({"type":"tell","placed":s.placed})

func _hide_stitches() -> void:
	if stitch_tween: stitch_tween.kill()
	%Knot.hide()
	%Parry.hide()
	%Ripple.hide()

func _stitch(mark: Node2D, at: Vector2, duration: float) -> void:
	_hide_stitches()
	mark.position=at
	mark.scale=Vector2(.46,.74)
	mark.modulate.a=1
	mark.show()
	stitch_tween=create_tween()
	stitch_tween.tween_property(mark,"scale",Vector2.ONE,duration*.35).set_trans(Tween.TRANS_BACK).set_ease(Tween.EASE_OUT)
	stitch_tween.tween_interval(duration*.28)
	stitch_tween.tween_property(mark,"modulate:a",0.0,duration*.37)
	stitch_tween.tween_callback(mark.hide)

func _fit_performers() -> void:
	var sprite_scale := minf(2.65,size.y/135.0)
	%Hero.scale = Vector2.ONE * sprite_scale
	%Enemy.scale = Vector2.ONE * sprite_scale

func _ready() -> void:
	resized.connect(_fit_performers)
	_fit_performers()
	%Cadence.timeout.connect(_present)
	%Finish.cue.connect(cue.emit)
	%Finish.caption.connect(_caption)
	%Finish.reveal.connect(finish_revealed.emit)

func _relic_effect(e: Dictionary, relic: Dictionary) -> void:
	var filling:bool=e.kind=="charge"
	%Hero.act(RELIC_ART.pose(relic.style,filling))
	if not filling: %Enemy.act("hit")
	var hand:Vector2=%HeroMark.position+Vector2(56,-140)
	var foe:Vector2=%EnemyMark.position+Vector2(-46,-131)
	%RelicStroke.play(relic.style,filling,hand,foe)
	var resource_name:String=relic.bank
	_caption(tr("%s banked") % resource_name if filling else tr("%s spent  /  %d extra damage") % [resource_name,e.amount])
	cue.emit(RELIC_ART.cue(relic.style,filling))

func _present() -> void:
	accent_playing=false
	if pending.is_empty():
		return
	var e:=pending.pop_front() as Dictionary
	if e.type=="tell":
		if state.phase=="playing" and state.placed==e.placed and state.intent.in_pairs==1 and %Enemy.animation!=&"tell":
			%Enemy.act("tell",true)
		if not pending.is_empty(): %Cadence.start(.01)
		return
	if e.type=="cascade":
		var n:=int(e.wave)
		_caption(tr("CASCADE_CAPTION") % n)
		_stitch(%Ripple,Vector2(size.x*.48,size.y*.34),.4)
		%Cadence.start(.18)
		return
	if e.type=="battle_end":
		%Hero.act("win" if e.won else "lose",true)
		%Enemy.act("lose" if e.won else "win",true)
		return
	var relic:=RELIC_ART.source(state.relics,e.get("source",""))
	if not relic.is_empty() and e.kind in ["charge","damage"]:
		_relic_effect(e,relic)
		accent_playing=true
		%Cadence.start(.44)
		return
	var hero_target:bool=e.target=="hero"
	var target:Control=%HeroMark if hero_target else %EnemyMark
	var source:=str(e.get("cause",str(e.source).capitalize()))
	var detail:=""
	var color:=Color("#fd886c")
	match e.kind:
		"damage":
			if hero_target:
				%Enemy.act("attack")
				%Hero.act("hit")
			else:
				%Hero.act("technique" if ability_names.has(e.source) else "attack")
				%Enemy.act("hit")
			detail="%d damage" % e.amount
			cue.emit("hit" if hero_target else ("technique" if ability_names.has(e.source) else "cut"))
		"prime":
			%Hero.act("bank")
			detail=tr("CATCH_BANK_CAPTION")
			_stitch(%Knot,%HeroMark.position+Vector2(47,-134),.48)
			cue.emit("bank")
			accent_playing=true
		"parry":
			%Hero.act("parry")
			%Enemy.act("hit")
			detail=tr("CATCH_PARRY_CAPTION") % int(e.amount)
			_stitch(%Parry,Vector2(size.x*.53,%HeroMark.position.y-127),.52)
			cue.emit("parry")
			accent_playing=true
		"interrupt":
			%Hero.act("technique")
			%Enemy.act("hit")
			detail="Attack interrupted"
			cue.emit("interrupt")
		"block","guard":
			%Hero.act("guard")
			if e.kind=="block": %Enemy.act("attack")
			color=Color("#cdeb85")
			detail="%d %s" % [e.amount,e.kind]
			cue.emit("fold")
		"heal":
			%Hero.act("heal")
			color=Color("#d9b9ed")
			detail="+%d HP" % e.amount
			cue.emit("bloom")
		_:
			detail=str(e.kind)
	_caption("%s    /    %s" % [source,detail])
	match e.kind:
		"prime": %Popup.text=tr("BANKED")
		"parry": %Popup.text=tr("PARRY")
		"interrupt": %Popup.text=tr("INTERRUPT")
		_: %Popup.text=("−" if e.kind=="damage" else "+")+str(int(e.amount))
	%Popup.position=target.position+Vector2(40,-168)
	%Popup.show()
	%Popup.modulate.a=1
	%Slash.position=target.position+Vector2(0,-136)
	%Slash.default_color=color
	%Slash.visible=e.kind in ["damage","interrupt"]
	if popup_tween: popup_tween.kill()
	popup_tween=create_tween()
	popup_tween.tween_property(%Popup,"position:y",%Popup.position.y-17,.22)
	if accent_playing:
		popup_tween.tween_interval(.10)
		popup_tween.tween_property(%Popup,"modulate:a",0.0,.15)
	else:
		popup_tween.parallel().tween_property(%Popup,"modulate:a",0.0,.35)
	popup_tween.tween_callback(%Slash.hide)
	%Cadence.start(.4 if accent_playing else (.12 if pending.size()>3 else .22))

func _caption(text:String) -> void:
	%Caption.text=text
	%CaptionBar.show()
	%CaptionBar.modulate.a=1
	if caption_tween: caption_tween.kill()
	caption_tween=create_tween()
	caption_tween.tween_interval(1.6)
	caption_tween.tween_property(%CaptionBar,"modulate:a",0.0,.3)
