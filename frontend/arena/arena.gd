extends Control

signal cue(key: String)
var pending: Array[Dictionary] = []
var caption_tween: Tween
var popup_tween: Tween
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

func observe(s: Dictionary, events: Array, reset_view: bool) -> void:
	var intent := str(state.get("intent",{}).get("name","Attack"))
	if reset_view or state.is_empty() or s.stage_id!=state.stage_id:
		reset(s)
	state=s
	for event in events:
		if event.type=="battle_end" or event.type=="effect":
			var e:Dictionary=event.duplicate()
			if e.get("source")=="intent":
				e["cause"]=intent
			pending.append(e)
	if %Cadence.is_stopped():
		_present()

func _fit_performers() -> void:
	var sprite_scale := minf(2.65,size.y/135.0)
	%Hero.scale = Vector2.ONE * sprite_scale
	%Enemy.scale = Vector2.ONE * sprite_scale

func _ready() -> void:
	resized.connect(_fit_performers)
	_fit_performers()
	%Cadence.timeout.connect(_present)

func _present() -> void:
	if pending.is_empty():
		return
	var e:=pending.pop_front() as Dictionary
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
			cue.emit("hit" if hero_target else ("lock" if e.source=="scout_strike" else ("technique" if e.source=="bias_cut" else "cut")))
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
	%Caption.text="%s    /    %s" % [source,detail]
	%CaptionBar.show()
	%CaptionBar.modulate.a=1
	if caption_tween: caption_tween.kill()
	caption_tween=create_tween()
	caption_tween.tween_interval(1.6)
	caption_tween.tween_property(%CaptionBar,"modulate:a",0.0,.3)
	%Popup.text="INTERRUPT" if e.kind=="interrupt" else ("−" if e.kind=="damage" else "+")+str(int(e.amount))
	%Popup.position=target.position+Vector2(40,-168)
	%Popup.show()
	%Popup.modulate.a=1
	%Slash.position=target.position+Vector2(0,-136)
	%Slash.default_color=color
	%Slash.visible=e.kind in ["damage","interrupt"]
	if popup_tween: popup_tween.kill()
	popup_tween=create_tween()
	popup_tween.tween_property(%Popup,"position:y",%Popup.position.y-17,.27)
	popup_tween.parallel().tween_property(%Popup,"modulate:a",0.0,.35)
	popup_tween.tween_callback(%Slash.hide)
	%Cadence.start(.13 if pending.size()>4 else .25)
