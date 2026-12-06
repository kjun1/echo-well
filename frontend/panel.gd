extends "res://canvas.gd"
## Render the observed drop field and journey, with a local overlay for input and menus.

const Arena = preload("res://arena.gd")
const SPLIT := 480
const CELL := 42
const FIELD := Vector2(25,112)
const CORRIDORS := ["Selvedge Shoal","Crossgrain Reach","Mantle Front"]
const CONTROLS := [
	["left","←","Left",81],["right","→","Right",89],["flip","↑","Flip",80],
	["soft_drop","↓","Lower",92],["hard_drop","SPACE","Lock",124],
	["pause","P","Pause",96],["new","R","Restart",107],["mute","M","Sound",110]
]
const START_BUTTON := Rect2(43,419,217,45)
const RESTART_BUTTON := Rect2(1007,565,217,46)
var arena := Arena.new()
var state := {}
var legal := []
var fresh := true
var paused := true
var muted := false
var offline := ""
var hover := ""
var end_reason := ""
var flash_cells: Array[Dictionary] = []
var flash_left := 0.0
var shift := Vector2.ZERO
var slide_left := 0.0

func _ready() -> void:
	super()
	arena.position = Vector2(SPLIT,180)
	arena.show_behind_parent = true
	add_child(arena)

func observe(snap: Dictionary, moves: Array, events: Array, reset_world: bool) -> void:
	var previous_intent := str(state.get("intent",{}).get("name","Enemy attack"))
	var previous: Variant = state.get("active")
	var incoming: Variant = snap.get("active")
	if reset_world or state.is_empty() or state.battle != snap.battle:
		arena.reset(int(snap.battle))
		flash_cells.clear()
		flash_left = 0
		shift = Vector2.ZERO
		slide_left = 0
		end_reason = ""
	elif previous != null and incoming != null and previous.id == incoming.id:
		var delta := Vector2(previous.x-incoming.x,previous.y-incoming.y)
		if delta != Vector2.ZERO:
			shift = delta*CELL
			slide_left = .065
	else:
		slide_left = 0
	state = snap
	legal = moves
	for e in events:
		match e.type:
			"clear":
				flash_cells.append(e)
			"battle_end":
				end_reason = str(e.reason)
	arena.observe(events,str(snap.phase),previous_intent)
	queue_redraw()

func _process(delta: float) -> void:
	slide_left = maxf(slide_left-delta,0)
	if not flash_cells.is_empty():
		flash_left += delta
		if flash_left >= .22:
			flash_left = 0
			flash_cells.pop_front()
	# Captions, tile movement and battle effects share a display clock, not a game clock.
	queue_redraw()

func set_hover(action: String) -> void:
	if action != hover:
		hover = action
		Input.set_default_cursor_shape(Input.CURSOR_ARROW if hover.is_empty() else Input.CURSOR_POINTING_HAND)
		queue_redraw()

func phase() -> String:
	return state.get("phase","")

func _draw() -> void:
	box(Rect2(0,0,1280,64),PAPER)
	box(Rect2(0,64,SPLIT,603),MIST)
	box(Rect2(SPLIT,64,800,116),PAPER)
	box(Rect2(SPLIT,525,800,142),PAPER)
	box(Rect2(0,667,1280,53),INK)
	_header()
	_loom()
	_battle_hud()
	_footer()
	if not offline.is_empty() or state.is_empty() or (phase()=="playing" and (fresh or paused)):
		_start_overlay()
	if offline.is_empty() and phase() in ["reward","won","lost"]:
		_camp()

func _header() -> void:
	# The folded mark cuts through a single piece of cloth.
	poly([Vector2(25,39),Vector2(40,14),Vector2(61,14),Vector2(45,39)],HOT)
	poly([Vector2(41,26),Vector2(61,14),Vector2(53,42),Vector2(34,48)],INK)
	text_at(Vector2(70,45),"PLEATWAKE",39,INK,display)
	line(Vector2(0,63),Vector2(1280,63),INK,2)
	var b := int(state.get("battle",1))
	var start_x := 832.0
	text_at(Vector2(659,36),"FLOCK ROUTE",12,QUIET,mono)
	for i in 3:
		var x := start_x+i*129
		if i<2:
			line(Vector2(x+13,31),Vector2(x+109,31),LINE,1.5)
		draw_circle(Vector2(x,31),9 if b==i+1 else 6,HOT if b==i+1 else (INK if i+1<b else LINE),true,-1,true)
		if b==i+1:
			draw_circle(Vector2(x,31),3,PAPER)
	text_at(Vector2(1147,37),"%02d / 03" % b,17,INK,mono)

func _loom() -> void:
	line(Vector2(479,64),Vector2(479,667),INK,2)
	text_at(Vector2(24,97),"Drop field",26,INK,display)
	text_at(Vector2(182,93),"LOCKS  %02d" % int(state.get("placed",0)),13,QUIET,mono)
	var size_px := Vector2(CELL*6,CELL*12)
	box(Rect2(FIELD-Vector2(2,2),size_px+Vector2(4,4)),DEEP,INK)
	for x in 7:
		line(FIELD+Vector2(x*CELL,0),FIELD+Vector2(x*CELL,size_px.y),Color("#294747"))
	for y in 13:
		line(FIELD+Vector2(0,y*CELL),FIELD+Vector2(size_px.x,y*CELL),Color("#294747"))
	if not state.is_empty():
		for y in state.board.size():
			for x in state.board[y].size():
				var id := int(state.board[y][x])
				if id:
					swatch(FIELD+Vector2(x,y)*CELL+Vector2.ONE*2,CELL-4,id)
		if state.active != null:
			var p: Dictionary = state.active
			for i in 2:
				if state.landing_y != null:
					var g := FIELD+Vector2(p.x,state.landing_y+i)*CELL+Vector2.ONE*4
					draw_rect(Rect2(g,Vector2.ONE*(CELL-8)),Color(TINTS[int(p.tiles[i])],.78),false,1.5)
					sigil(g+Vector2.ONE*(CELL-8)/2.0,int(p.tiles[i]),6,Color(TINTS[int(p.tiles[i])],.65))
				var pos := FIELD+Vector2(p.x,p.y+i)*CELL+Vector2.ONE*2
				swatch(pos+shift*(slide_left/.065),CELL-4,int(p.tiles[i]))
			var center_x := FIELD.x+(float(p.x)+.5)*CELL
			poly([Vector2(center_x-5,105),Vector2(center_x+5,105),Vector2(center_x,111)],HOT)
		_draw_wave()
	_draw_deck()
	text_at(Vector2(25,647),"Join 3+ matching sigils edge to edge.",15,INK)

func _draw_wave() -> void:
	if flash_cells.is_empty():
		return
	var e: Dictionary = flash_cells.front()
	var fade := 1-flash_left/.22
	for i in e.cells.size():
		var p := FIELD+Vector2(e.cells[i][0]+.5,e.cells[i][1]+.5)*CELL
		draw_arc(p,8+(1-fade)*15,0,TAU,20,Color(TINTS[int(e.tiles[i])],fade),2,true)
		draw_circle(p,8*fade,Color(PAPER,fade*.7),true,-1,true)

func _draw_deck() -> void:
	var x := 299.0
	text_at(Vector2(x,95),"NEXT DRAW",13,QUIET,mono)
	box(Rect2(x,111,158,105),PAPER,LINE)
	if state.get("next") != null:
		var next: Dictionary = state.next
		swatch(Vector2(x+19,123),34,int(next.tiles[0]))
		swatch(Vector2(x+19,159),34,int(next.tiles[1]))
		text_at(Vector2(x+64,145),SIGILS[int(next.tiles[0])],16)
		text_at(Vector2(x+64,182),SIGILS[int(next.tiles[1])],16)
	line(Vector2(x,235),Vector2(457,235),LINE)
	text_at(Vector2(x,261),"Pattern deck",20,INK,display)
	var deck: Array = state.get("deck",[])
	text_at(Vector2(x,283),"%d entries  /  %d undrawn" % [deck.size(),int(state.get("remaining",0))],12,QUIET)
	for i in deck.size():
		var top := 300.0+i*27
		var entry: Dictionary = deck[i]
		text_at(Vector2(x+1,top+14),"%02d" % int(entry.id),12,QUIET,mono)
		for j in 2:
			swatch(Vector2(x+35+j*24,top),19,int(entry.tiles[j]))
		line(Vector2(x+91,top+9),Vector2(454,top+9),LINE)
	line(Vector2(x,533),Vector2(457,533),LINE)
	for i in 3:
		var y := 549.0+i*28
		swatch(Vector2(x,y),19,i+1)
		text_at(Vector2(x+29,y+15),["Cut · attack","Fold · guard","Bloom · heal"][i],15,INK)

func _battle_hud() -> void:
	var n := clampi(int(state.get("battle",1))-1,0,2)
	text_at(Vector2(505,100),CORRIDORS[n],31,INK,display)
	text_at(Vector2(1034,96),"WIND CORRIDOR  /  %02d" % (n+1),13,QUIET,mono)
	line(Vector2(505,114),Vector2(1255,114),LINE)
	_hp(Vector2(506,140),"Neri",int(state.get("hp",0)),int(state.get("max_hp",0)),false)
	_hp(Vector2(938,140),state.get("enemy","…"),int(state.get("enemy_hp",0)),int(state.get("enemy_max_hp",0)),true)
	if not state.is_empty():
		box(Rect2(809,121,92,30),MIST)
		text_at(Vector2(816,140),"GUARD",12,QUIET,mono)
		text_at(Vector2(871,142),str(int(state.guard)),18,INK,display)
	box(Rect2(480,525,800,45),DEEP)
	text_at(Vector2(505,553),"INTENT",13,LIME,mono)
	if not state.is_empty():
		var intent: Dictionary = state.intent
		text_at(Vector2(576,555),str(intent.name),20,PAPER,display)
		var when := "NEXT LOCK" if int(intent.in_pairs)==1 else "IN %d LOCKS" % int(intent.in_pairs)
		if phase()!="playing":
			when = "RESOLVED"
		text_at(Vector2(807,553),"%d DMG   /   %s" % [intent.damage,when],15,PAPER,mono)
		if intent.get("cut_interrupt",false) and phase()=="playing":
			var hint := "CUT TO INTERRUPT" if int(intent.in_pairs)==1 else "CUT ON ATTACK LOCK"
			text_at(Vector2(1067,553),hint,13,LIME,mono)
	var caption: String = arena.last_caption
	if not caption.is_empty():
		box(Rect2(497,488,328,28),Color(DEEP,.92))
		text_at(Vector2(510,508),caption,14,PAPER,mono)
	text_at(Vector2(505,598),"NERI'S TECHNIQUE",12,QUIET,mono)
	text_at(Vector2(504,634),"Bias Cut",28,INK,display)
	line(Vector2(693,596),Vector2(693,645),LINE)
	text_at(Vector2(714,613),"Clear Fold on the enemy's attack lock to counter.",17,INK)
	text_at(Vector2(714,638),"Every lock also deals a 1-damage scout strike.",15,QUIET)

func _hp(p: Vector2, title: String, hp: int, maximum: int, enemy: bool) -> void:
	text_at(p,title,19,INK)
	text_at(p+Vector2(137,0),"%d / %d HP" % [hp,maximum],14,INK,mono,155,HORIZONTAL_ALIGNMENT_RIGHT)
	box(Rect2(p+Vector2(0,10),Vector2(292,9)),Color("#bdc8b9"))
	if maximum>0:
		box(Rect2(p+Vector2(0,10),Vector2(292*float(hp)/maximum,9)),HOT if enemy else INK)

func _controls() -> Array[Rect2]:
	var out: Array[Rect2] = []
	var x := 24.0
	for row in CONTROLS:
		out.append(Rect2(x,678,row[3],32))
		x += float(row[3])+12.0
	return out

func _enabled(action: String) -> bool:
	if action == "mute": return true
	if not offline.is_empty() or state.is_empty(): return false
	if action == "new": return true
	if action == "pause": return phase()=="playing" and not fresh
	return not paused and phase()=="playing" and action in legal

func _footer() -> void:
	var rects := _controls()
	for i in CONTROLS.size():
		var row: Array = CONTROLS[i]
		var enabled := _enabled(row[0])
		var r: Rect2 = rects[i]
		var c := PAPER if enabled else Color("#91a69b")
		if hover == row[0] and enabled:
			box(r,Color("#41615b"))
		var cap := 46 if row[1]=="SPACE" else 22
		box(Rect2(r.position+Vector2(2,4),Vector2(cap,23)),Color("#37534c"),Color("#6c8273"))
		text_at(r.position+Vector2(2,20),row[1],12,c,mono,cap,HORIZONTAL_ALIGNMENT_CENTER)
		var label: String = row[2]
		if row[0]=="mute": label="Muted" if muted else "Sound"
		text_at(r.position+Vector2(cap+9,22),label,14,c)
	text_at(Vector2(1000,699),"Guide the flock across the front.",14,PAPER,body_font,251,HORIZONTAL_ALIGNMENT_RIGHT)

func _button(r:Rect2, action:String, label:String) -> void:
	box(r,LIME if hover==action else INK)
	text_at(r.position+Vector2(0,r.size.y/2+6),label,16,INK if hover==action else PAPER,display,r.size.x,HORIZONTAL_ALIGNMENT_CENTER)

func _start_overlay() -> void:
	box(Rect2(FIELD,Vector2(252,504)),Color(DEEP,.77))
	box(Rect2(34,239,234,240),PAPER,INK,1)
	box(Rect2(34,239,234,5),HOT)
	var heading := "Lead the flock"
	var copy := "Join 3 matching sigils edge to edge to attack, guard or heal."
	var cta := "ENTER  /  SET OUT"
	if not offline.is_empty():
		heading = "Signal lost"
		copy = offline+" Check the local server, then reconnect."
		cta = "ENTER  /  RECONNECT"
	elif state.is_empty():
		heading = "Connecting"
		copy = "Opening the local journey…"
	elif not fresh:
		heading = "At rest"
		copy = "The battle and falling pair are paused."
		cta = "ENTER  /  RESUME"
	text_at(Vector2(46,294),heading,29,INK,display)
	draw_multiline_string(body_font,Vector2(46,328),copy,HORIZONTAL_ALIGNMENT_LEFT,205,16,-1,INK)
	if not state.is_empty() or not offline.is_empty():
		_button(START_BUTTON,"primary",cta)

func _offer_rect(i: int) -> Rect2:
	return Rect2(510+i*247,306,233,258)

func _deck_change(before: Array, after: Array) -> Dictionary:
	var by_id := {}
	for entry in before:
		by_id[int(entry.id)] = entry
	for entry in after:
		var old: Variant = by_id.get(int(entry.id))
		if old == null or old.tiles != entry.tiles:
			return {"old":old,"new":entry}
		by_id.erase(int(entry.id))
	if not by_id.is_empty():
		return {"old":by_id.values()[0],"new":null}
	return {"old":null,"new":null}

func _camp() -> void:
	box(Rect2(480,180,800,487),Color(PAPER,.96))
	var reward := phase()=="reward"
	var winner := phase()=="won"
	text_at(Vector2(510,216),"CORRIDOR %02d   /   %s" % [int(state.battle),"CLEAR" if reward or winner else "LOST"],13,QUIET,mono)
	var title := "Edit your pattern deck" if reward else ("Passage complete" if winner else "The flock is scattered")
	text_at(Vector2(505,263),title,43,INK,display)
	if reward:
		text_at(Vector2(510,288),"Choose one change for future draws. Your HP carries into the next front.",16,QUIET)
		for i in state.offers.size():
			_offer(i,state.offers[i])
		text_at(Vector2(510,612),"Press a number key or click its pattern.",15,QUIET)
	else:
		var reason := "Neri guided the flock through all three fronts." if winner else ("The drop field filled before the passage opened." if "block" in end_reason or "top" in end_reason else "The crossing ended before the flock could pass.")
		text_at(Vector2(510,293),reason,17,QUIET)
		for i in state.summary.size():
			var row: Dictionary = state.summary[i]
			var y: float = 353.0+i*56
			line(Vector2(511,y-24),Vector2(1243,y-24),LINE)
			text_at(Vector2(511,y),"0%d" % int(row.battle),16,QUIET,mono)
			text_at(Vector2(557,y),str(row.enemy),19,INK,display)
			text_at(Vector2(848,y),"%d locks   /   %d HP" % [row.placed,row.hp],16,INK,mono)
			text_at(Vector2(1130,y),"Passed" if row.won else "Lost",16,QUIET)
		_button(RESTART_BUTTON,"primary","ENTER  /  NEW JOURNEY")

func _offer(index: int, offer: Dictionary) -> void:
	var r := _offer_rect(index)
	var action := "pick:%d" % index
	box(r,LIME if hover==action else PAPER,INK)
	box(Rect2(r.position,Vector2(r.size.x,4)),[HOT,LIME,BLOOM][index%3])
	text_at(r.position+Vector2(14,31),"[%d]" % (index+1),16,INK,mono)
	text_at(r.position+Vector2(13,67),str(offer.name),23,INK,display)
	draw_multiline_string(body_font,r.position+Vector2(14,97),str(offer.description),HORIZONTAL_ALIGNMENT_LEFT,205,14,-1,QUIET)
	var change := _deck_change(state.deck,offer.deck_after)
	for j in 2:
		var entry: Variant = change.old if j==0 else change.new
		var x := 14+j*107
		text_at(r.position+Vector2(x,159),"BEFORE" if j==0 else "AFTER",12,QUIET,mono)
		if entry==null:
			text_at(r.position+Vector2(x,189),"—",18,QUIET)
		else:
			for k in 2:
				swatch(r.position+Vector2(x+k*29,170),26,int(entry.tiles[k]))
	line(r.position+Vector2(13,212),r.position+Vector2(r.size.x-13,212),LINE)
	text_at(r.position+Vector2(14,239),"%d → %d entries" % [state.deck.size(),offer.deck_after.size()],15,INK,mono)

func action_at(point:Vector2) -> String:
	if not offline.is_empty() or phase()=="playing" and (paused or fresh):
		if START_BUTTON.has_point(point): return "primary"
	elif phase()=="reward":
		for i in state.offers.size():
			if _offer_rect(i).has_point(point): return "pick:%d" % i
	elif phase() in ["won","lost"] and RESTART_BUTTON.has_point(point):
		return "primary"
	var rects := _controls()
	for i in rects.size():
		if rects[i].has_point(point) and _enabled(CONTROLS[i][0]):
			return CONTROLS[i][0]
	return ""
