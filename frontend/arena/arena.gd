extends Control

signal cue(key: String)
var pending: Array[Dictionary] = []
var caption_tween: Tween
var popup_tween: Tween
var stitch_tween: Tween
var accent_playing := false
var state := {}
var pose_errors: Array[String] = []

func reset(next: Dictionary) -> void:
	pending.clear()
	%Cadence.stop()
	%Sky.stage_key=str(next.stage_id)
	%Sky.palette=Color(str(next.enemy_tint)).lerp(Color("#719395"),.67)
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

func observe(s: Dictionary, events: Array, reset_view: bool) -> void:
	var previous := state
	var intent := str(previous.get("intent",{}).get("name","Attack"))
	if reset_view or previous.is_empty() or s.stage_id!=previous.stage_id:
		reset(s)
	state=s
	for event in events:
		match event.type:
			"locked":
				cue.emit("lock")
				# A new placement need not wait for obsolete hit labels. Keep earned signature reactions.
				pending = pending.filter(func(c): return c.type=="cascade" or c.get("kind") in ["prime","parry","interrupt"])
				if not accent_playing: %Cadence.stop()
			"clear":
				if int(event.wave)>1:
					pending.append({"type":"cascade","wave":int(event.wave)})
			"battle_end", "effect":
				var e: Dictionary=event.duplicate()
				if e.get("source")=="intent": e["cause"]=intent
				pending.append(e)
	var advanced: bool=reset_view or previous.is_empty() or previous.get("placed")!=s.placed or previous.get("stage_id")!=s.stage_id
	if advanced and s.phase=="playing":
		if s.intent.in_pairs==1 and %Enemy.sprite_frames.has_animation("tell"):
			pending.append({"type":"tell","placed":s.placed})
		elif %Enemy.animation==&"tell":
			%Enemy.act("idle")
	if %Cadence.is_stopped():
		_present()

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

func _present() -> void:
	accent_playing=false
	if pending.is_empty():
		return
	var e:=pending.pop_front() as Dictionary
	if e.type=="tell":
		if state.phase=="playing" and state.placed==e.placed and state.intent.in_pairs==1:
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
				%Hero.act("technique" if e.source=="bias_cut" else "attack")
				%Enemy.act("hit")
			detail="%d damage" % e.amount
			cue.emit("hit" if hero_target else ("technique" if e.source=="bias_cut" else "cut"))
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
