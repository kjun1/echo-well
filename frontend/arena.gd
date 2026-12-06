extends "res://canvas.gd"
## The arena consumes narrated effects. Keyframes can overlap new inputs; no clip advances the battle.

const NAMES := ["neri","kite_mite","hem_heron","long_mantle"]
const ROWS := {"idle":0,"attack":1,"hit":2,"guard":3,"heal":4,"win":5,"lose":6}
const LEFT_ACTOR := Vector2(206,307)
const RIGHT_ACTOR := Vector2(604,298)
const SKY_TOP := [Color("#c6dbd3"),Color("#cad2df"),Color("#dfc9cf")]
const SKY_FLOOR := [Color("#f3efda"),Color("#ece8ce"),Color("#edddd1")]
const RIDGE := [Color("#85a5a1"),Color("#91a1b1"),Color("#a68e9e")]
var sheets := {}
var atlas_errors: Array[String] = []
var region := 0
var phase := ""
var elapsed := 0.0
var hero_pose := "idle"
var foe_pose := "idle"
var hero_left := 0.0
var foe_left := 0.0
var pending: Array[Dictionary] = []
var effect := {}
var effect_left := 0.0
var last_caption := ""
var resting := false
signal cue_sound(kind: String)

func _ready() -> void:
	super()
	texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	for atlas_name in NAMES:
		var path := "res://art/%s.png" % atlas_name
		var atlas := Image.load_from_file(path)
		if atlas == null or atlas.is_empty() or atlas.get_size() != Vector2i(512,896):
			atlas_errors.append(atlas_name)
			push_error("Missing 4x7 actor atlas: "+path)
		else:
			sheets[atlas_name] = ImageTexture.create_from_image(atlas)

func reset(battle: int) -> void:
	region = clampi(battle-1,0,2)
	pending.clear()
	effect = {}
	effect_left = 0
	hero_pose = "idle"
	foe_pose = "idle"
	hero_left = 0
	foe_left = 0
	last_caption = ""
	queue_redraw()

func observe(events: Array, current_phase: String, previous_intent: String) -> void:
	phase = current_phase
	for e in events:
		if e.type == "effect":
			var cue: Dictionary = e.duplicate()
			if e.source == "intent":
				cue["cause_name"] = previous_intent
			pending.append(cue)
		elif e.type == "battle_end":
			pending.append(e)
	queue_redraw()

func _process(delta: float) -> void:
	elapsed += delta
	effect_left = maxf(0,effect_left-delta)
	hero_left = maxf(0,hero_left-delta)
	foe_left = maxf(0,foe_left-delta)
	if not pending.is_empty() and effect_left <= 0.0:
		_present(pending.pop_front())
	queue_redraw()

func _present(event: Dictionary) -> void:
	if event.type == "battle_end":
		hero_pose = "win" if event.won else "lose"
		foe_pose = "lose" if event.won else "win"
		hero_left = 0.56
		foe_left = 0.56
		return
	effect = event
	effect_left = .28 if pending.size() < 4 else .12
	var hero: bool = event.target == "hero"
	var kind := str(event.kind)
	var name_of_source := str(event.get("cause_name", str(event.source).replace("_"," ").capitalize()))
	match kind:
		"damage":
			hero_pose = "hit" if hero else "attack"
			foe_pose = "attack" if hero else "hit"
			hero_left = .37
			foe_left = .37
			last_caption = "%s  /  %d damage" % [name_of_source,event.amount]
			cue_sound.emit("hit" if hero else ("lock" if event.source == "scout_strike" else "cut"))
		"guard", "block":
			hero_pose = "guard"
			hero_left = .42
			if kind == "block":
				foe_pose = "attack"
				foe_left = .34
			last_caption = "%s  /  %d %s" % [name_of_source,event.amount,"blocked" if kind == "block" else "guard"]
			cue_sound.emit("fold")
		"heal":
			hero_pose = "heal"
			hero_left = .48
			last_caption = "%s  /  +%d HP" % [name_of_source,event.amount]
			cue_sound.emit("bloom")
		"interrupt":
			hero_pose = "attack"
			foe_pose = "hit"
			hero_left = .4
			foe_left = .43
			last_caption = "Cut  /  Lunge interrupted"
			cue_sound.emit("cut")

func _draw() -> void:
	var w := 800.0
	var h := 345.0
	draw_polygon(PackedVector2Array([Vector2.ZERO,Vector2(w,0),Vector2(w,h),Vector2(0,h)]),
		PackedColorArray([SKY_TOP[region],SKY_TOP[region],SKY_FLOOR[region],SKY_FLOOR[region]]))
	var sky: Color = RIDGE[region]
	# Cut-paper bands sit far behind the actors. Each corridor has its own folded horizon.
	draw_circle(Vector2(637-region*98,87),56,Color(SKY_FLOOR[region],.70),true,-1,true)
	for i in 14:
		var x := 10+float(i*157%730)
		var y := 29+float(i*41%170)
		var drift := sin(elapsed*.12+i)*4
		line(Vector2(x+drift,y),Vector2(x+24+drift,y-3),Color(PAPER,.50))
	for i in 3:
		var contour: Array = [Vector2(0,h),Vector2(0,218+i*24)]
		for j in range(1,17):
			var y := 218+i*24 + 15*sin(j*.81+region*.7+i)+9*cos(j*1.73+i)
			if region==1: y -= 33*maxf(0,sin(j*1.7))
			if region==2: y += 25*cos(j*.7)
			contour.append(Vector2(j*50,y))
		contour.append(Vector2(w,h))
		poly(contour,SKY_FLOOR[region].lerp(sky,.18+i*.16))
	# A flock of smaller cloth wings gives the journey a sense of distance.
	for i in 7:
		var x := fmod(i*129.0+elapsed*4.2,850.0)-24.0
		var y := 109+34*sin(i*1.18)+sin(elapsed*.8+i)*2
		if x > 18 and x < 776:
			var size_px := 8.0+i%3*2.0
			var arm := 4.0+sin(elapsed*1.6+i)*3.2
			poly([Vector2(x-size_px,y-arm),Vector2(x+1,y),Vector2(x+size_px*.7,y-arm-1),Vector2(x+3,y+3)],Color(sky,.68))
	_foreground()
	_actor("neri", LEFT_ACTOR, hero_pose, hero_left, true)
	_actor(NAMES[region+1],RIGHT_ACTOR,foe_pose,foe_left,false)
	if effect_left > 0 and not effect.is_empty():
		_fx()

func _foreground() -> void:
	poly([Vector2(0,310),Vector2(129,287),Vector2(276,288),Vector2(355,313),Vector2(166,331),Vector2(0,338)],Color("#b6c6b0"))
	poly([Vector2(0,338),Vector2(166,331),Vector2(355,313),Vector2(243,342),Vector2(0,345)],Color("#77928b"))
	poly([Vector2(436,313),Vector2(541,289),Vector2(693,284),Vector2(800,294),Vector2(800,319),Vector2(570,327)],Color("#b8bea5"))
	line(Vector2(0,321),Vector2(155,302),Color(PAPER,.65),2)
	line(Vector2(566,302),Vector2(785,297),Color(PAPER,.63),2)

func _actor(atlas_name: String, feet: Vector2, pose: String, time_left: float, is_hero: bool) -> void:
	if not sheets.has(atlas_name):
		return
	var persistent := phase in ["lost","won","reward"] and pose in ["win","lose"]
	var show_pose := pose if time_left > 0 or persistent else "idle"
	var frame := int(elapsed*(3.5 if is_hero else 2.9))%4
	if show_pose != "idle":
		frame = clampi(int((1.0-time_left/.48)*4),0,3)
	var scale_px := 2.64 if is_hero else 2.74
	var size_px := Vector2.ONE*128*scale_px
	draw_texture_rect_region(sheets[atlas_name],Rect2(feet-Vector2(64,115)*scale_px,size_px),Rect2(frame*128,ROWS[show_pose]*128,128,128))

func _fx() -> void:
	var hero: bool = effect.target == "hero"
	var p := (LEFT_ACTOR if hero else RIGHT_ACTOR)-Vector2(0,154)
	var amount := int(effect.amount)
	var fade := clampf(effect_left/.25,0.0,1.0)
	var tint := HOT if effect.kind == "damage" else (BLOOM if effect.kind == "heal" else LIME)
	if effect.kind == "damage":
		for i in 3:
			var q := p+Vector2(i*11-15,i*4)
			var span := Vector2(35,-18)*(1.1-fade*.38)
			line(q-span,q+span,Color(tint,fade),3)
	else:
		draw_arc(p,30+(1-fade)*22,0,TAU,24,Color(tint,fade),4,true)
	if effect.kind=="interrupt":
		text_at(p+Vector2(-50,-32),"INTERRUPT",22,INK,display)
	elif amount>0:
		var prefix := "−" if effect.kind=="damage" else "+"
		if effect.kind=="block": prefix="BLOCK "
		text_at(p+Vector2(32,-36-12*(1-fade)),prefix+str(amount),24,INK,display)
