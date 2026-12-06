extends Node2D
## Draw server observations and short-lived echoes from clear events.

const BG := Color("#111c20")
const FACE := Color("#19282d")
const INK := Color("#f3ebd5")
const MUTED := Color("#a0b4ad")
const LINE := Color("#3d5355")
const COPPER := Color("#efaa72")
const MINT := Color("#84d3bb")
const PALETTE := [Color.TRANSPARENT, Color("#84d3bb"), Color("#f2ba76"), Color("#ec8f84"), Color("#b3a1e0")]
const WELL := Vector2(397, 99)
const CELL := 42
const WIDTH := 6
const HEIGHT := 12
const WAVE_TIME := 0.32
const KEYS := [
	["left","←","Left",82.0], ["right","→","Right",86.0], ["flip","↑","Flip",82.0],
	["soft_drop","↓","Soft drop",129.0], ["hard_drop","SPACE","Hard drop",145.0],
	["pause","P","Pause",104.0], ["new","R","Restart",132.0], ["mute","M","Sound",129.0]
]

var snapshot := {}
var legal := []
var best := 0
var muted := false
var fresh := true
var paused := true
var failure := ""
var sans: Font = ThemeDB.fallback_font
var mono := SystemFont.new()
var serif := SystemFont.new()
var pulses: Array[Dictionary] = []
var pulse_left := 0.0
var last_wave := 0
var last_points := 0
var hover := ""
var grain := PackedVector2Array()
var shift := Vector2.ZERO
var slide_left := 0.0
var lock_cells: Array = []
var lock_left := 0.0

func _ready() -> void:
	mono.font_names = PackedStringArray(["IBM Plex Mono", "DejaVu Sans Mono", "Menlo", "Consolas"])
	serif.font_names = PackedStringArray(["Baskervville", "Liberation Serif", "DejaVu Serif", "Georgia"])
	var rng := RandomNumberGenerator.new()
	rng.seed = 7819
	for i in 1600:
		grain.append(Vector2(rng.randf_range(0,1040), rng.randf_range(0,680)))

func set_hover(action: String) -> void:
	if hover == action:
		return
	hover = action
	Input.set_default_cursor_shape(Input.CURSOR_POINTING_HAND if not hover.is_empty() else Input.CURSOR_ARROW)
	queue_redraw()

func reset_effects() -> void:
	pulses.clear()
	pulse_left = 0.0
	last_wave = 0
	last_points = 0
	shift = Vector2.ZERO
	slide_left = 0.0
	lock_cells.clear()
	lock_left = 0.0

func observe(next_snapshot: Dictionary) -> void:
	var previous: Variant = snapshot.get("active")
	var incoming: Variant = next_snapshot.get("active")
	if previous != null and incoming != null and previous.id == incoming.id:
		var offset := Vector2(previous.x - incoming.x, previous.y - incoming.y)
		if offset != Vector2.ZERO:
			shift = offset * CELL
			slide_left = 0.07
	else:
		slide_left = 0.0
	snapshot = next_snapshot

func impact(event: Dictionary) -> void:
	lock_cells = [Vector2i(event.x,event.y), Vector2i(event.x,event.y+1)]
	lock_left = 0.12

func echo(event: Dictionary) -> void:
	pulses.append(event)

func animate(delta: float) -> int:
	if slide_left > 0 or lock_left > 0:
		slide_left = maxf(slide_left - delta, 0)
		lock_left = maxf(lock_left - delta, 0)
		queue_redraw()
	if pulses.is_empty():
		return 0
	var sound_wave := 0
	if pulse_left <= 0:
		last_wave = int(pulses[0].wave)
		last_points = int(pulses[0].points)
		pulse_left = WAVE_TIME
		sound_wave = last_wave
	pulse_left = maxf(pulse_left - delta, 0)
	if pulse_left <= 0:
		pulses.pop_front()
	queue_redraw()
	return sound_wave

func _txt(pos: Vector2, value: String, font: Font, px: int, color: Color) -> void:
	draw_string(font, pos, value, HORIZONTAL_ALIGNMENT_LEFT, -1, px, color)

func _rule(a: Vector2, b: Vector2, c := LINE) -> void:
	draw_line(a, b, c, 1.0, true)

func _draw() -> void:
	draw_rect(Rect2(0,0,1040,680), BG)
	for p in grain:
		draw_rect(Rect2(p, Vector2(1,1)), Color(1,1,1,0.05))
	_header()
	_left_panel()
	_well()
	_right_panel()
	_footer()

func _header() -> void:
	for i in 3:
		draw_arc(Vector2(57,43), 5.0 + i * 4, PI * 0.10, PI * 1.90, 40, COPPER, 1.8, true)
	draw_circle(Vector2(57,43), 2.3, COPPER)
	_txt(Vector2(83,48), "ECHO WELL", mono, 20, INK)
	var online := not snapshot.is_empty() and failure.is_empty()
	draw_circle(Vector2(840,41), 3.7, MINT if online else COPPER)
	_txt(Vector2(854,46), "LOCAL SIGNAL" if online else "NO SIGNAL", mono, 13, MUTED)
	_rule(Vector2(42,68), Vector2(998,68))
	_rule(Vector2(42,68), Vector2(94,68), COPPER)

func _left_panel() -> void:
	_txt(Vector2(46,115), "FALLING-STONE PUZZLE", sans, 15, COPPER)
	_txt(Vector2(40,196), "Echo", serif, 98, INK)
	_txt(Vector2(41,267), "Well.", serif, 98, INK)
	_contours()
	_rule(Vector2(45,390),Vector2(321,390))
	_txt(Vector2(46,424), "How to make an echo", sans, 20, INK)
	var demo_y := 467.0
	for i in 3:
		var p := Vector2(71 + i * 49, demo_y)
		draw_rect(Rect2(p-Vector2(20,20), Vector2(40,40)), FACE)
		_stone(p, 1 if i != 1 else 2, 28)
	draw_line(Vector2(47,494),Vector2(193,494), MINT, 1)
	draw_line(Vector2(47,489),Vector2(47,494), MINT, 1)
	draw_line(Vector2(193,489),Vector2(193,494), MINT, 1)
	_txt(Vector2(207,474), "+30 points", sans, 16, MINT)
	_txt(Vector2(46,536), "Same ends, different middle.", sans, 18, INK)
	_txt(Vector2(46,564), "Clear three across or down.", sans, 15, MUTED)
	_txt(Vector2(46,588), "Each extra wave scores more.", sans, 15, MUTED)

func _contours() -> void:
	# The dotted depth marker cuts across the rock strata.
	for j in 12:
		var pts := PackedVector2Array()
		for i in 93:
			var u := i / 92.0
			var basin := 1.0 - cos(TAU * u)
			var y := 289.0 + j * 4.5 + basin * (12 + 1.8 * sin(PI*u + j * 0.19))
			y += 4 * sin(3.7 * TAU * u + j * 0.23) + 2.7 * sin(u * 58 + 1.7)
			pts.append(Vector2(46 + 274 * u,y))
		var shade := LINE.lerp(COPPER, 0.20 + 0.52 * (1 - j / 11.0))
		draw_polyline(pts, shade, 1.15, true)
	draw_dashed_line(Vector2(192,281),Vector2(192,370), Color("#938674"),1,3)
	draw_circle(Vector2(192,320),3.5, COPPER)

func _well() -> void:
	draw_rect(Rect2(366,84,314,534), FACE)
	draw_rect(Rect2(366,84,314,534), LINE, false)
	draw_rect(Rect2(WELL-Vector2.ONE,Vector2(WIDTH*CELL+2,HEIGHT*CELL+2)), Color("#56706c"),false)
	draw_rect(Rect2(WELL, Vector2(WIDTH*CELL,HEIGHT*CELL)), Color("#0b161a"))
	for y in HEIGHT+1:
		var y_px := WELL.y + y * CELL
		_rule(Vector2(WELL.x,y_px),Vector2(WELL.x+WIDTH*CELL,y_px),Color("#26373a"))
		_rule(Vector2(383 if y%3 == 0 else 388,y_px),Vector2(392,y_px), MUTED if y%3 == 0 else LINE)
		if y < HEIGHT and y%3 == 0:
			_txt(Vector2(373,y_px+14),"%02d" % y,mono,10,MUTED)
	for x in WIDTH+1:
		var x_px := WELL.x + x * CELL
		_rule(Vector2(x_px,WELL.y),Vector2(x_px,WELL.y+HEIGHT*CELL),Color("#26373a"))
	for sx in [374,672]:
		for sy in [91,611]:
			draw_circle(Vector2(sx,sy), 2.6, LINE)
			_rule(Vector2(sx-1,sy+1),Vector2(sx+1,sy-1),BG)
	if not snapshot.is_empty():
		var board: Array = snapshot.board
		for y in board.size():
			for x in board[y].size():
				var color_id := int(board[y][x])
				if color_id > 0:
					_cell(Vector2i(x,y),color_id)
		if snapshot.active != null:
			var piece: Dictionary = snapshot.active
			if snapshot.landing_y != null:
				for i in 2:
					var center := _center(int(piece.x),int(snapshot.landing_y)+i)
					_outline(center, int(piece.stones[i]))
			for i in 2:
				_cell(Vector2i(int(piece.x),int(piece.y)+i),int(piece.stones[i]), shift * (slide_left / 0.07))
			var cursor_x := _center(int(piece.x),0).x
			draw_colored_polygon(PackedVector2Array([Vector2(cursor_x-4,90),Vector2(cursor_x+4,90),Vector2(cursor_x,96)]),COPPER)
		if lock_left > 0:
			for coord in lock_cells:
				var center := _center(coord.x, coord.y)
				draw_rect(Rect2(center-Vector2(18,18),Vector2(36,36)),Color(INK,0.38 * lock_left / 0.12),false,2)
		if not pulses.is_empty() and pulse_left > 0:
			var ratio := pulse_left / WAVE_TIME
			for coord in pulses[0].cells:
				var center := _center(int(coord[0]),int(coord[1]))
				draw_circle(center, 17 * ratio + 1, Color(INK,ratio*0.42))
				draw_arc(center, 24 - ratio*14, 0, TAU, 32, Color(MINT,ratio), 1.5, true)
	if not _overlay_title().is_empty():
		_overlay()

func _center(x: int, y: int) -> Vector2:
	return WELL + Vector2(x + 0.5, y + 0.5) * CELL

func _cell(grid: Vector2i, color_id: int, offset := Vector2.ZERO) -> void:
	var center := _center(grid.x,grid.y) + offset
	var shade: Color = PALETTE[color_id]
	draw_rect(Rect2(center - Vector2(19,19), Vector2(38,38)), BG.lerp(shade, 0.12))
	draw_rect(Rect2(center - Vector2(19,19), Vector2(38,38)), BG.lerp(shade, 0.32),false)
	_stone(center,color_id,29)

func _shape(center: Vector2, sides: int, radius: float, start_angle: float) -> PackedVector2Array:
	var points := PackedVector2Array()
	for i in sides:
		points.append(center + Vector2.from_angle(start_angle + TAU * i / sides) * radius)
	return points

func _stone(center: Vector2, color_id: int, size_px: float) -> void:
	var shade: Color = PALETTE[color_id]
	var r := size_px / 2
	var inner := BG.lerp(shade, 0.19)
	match color_id:
		1:
			draw_circle(center,r,shade,true,-1,true)
			draw_arc(center,r*0.49,0,TAU,28,inner,2.4,true)
		2:
			draw_colored_polygon(_shape(center,3,r*1.22,-PI/2),shade)
			draw_line(center + Vector2(-4,3),center + Vector2(4,3),inner,2.3,true)
		3:
			draw_colored_polygon(_shape(center,4,r*1.15,0),shade)
			draw_colored_polygon(_shape(center,4,r*0.40,0),inner)
		4:
			draw_colored_polygon(_shape(center,6,r*1.08,0),shade)
			draw_line(center + Vector2(-4,-4),center+Vector2(-4,4),inner,2.0,true)
			draw_line(center + Vector2(3,-4),center+Vector2(3,4),inner,2.0,true)

func _outline(p: Vector2, color_id: int) -> void:
	var color := Color(PALETTE[color_id],0.55)
	for sx in [-1,1]:
		for sy in [-1,1]:
			var a := p + Vector2(16*sx,16*sy)
			_rule(a, a-Vector2(7*sx,0),color)
			_rule(a, a-Vector2(0,7*sy),color)
	draw_circle(p,2,color)

func _overlay_title() -> String:
	if not failure.is_empty(): return "No connection"
	if snapshot.is_empty(): return "Connecting…"
	if snapshot.over: return "Entrance blocked"
	if fresh: return "Ready to drop?"
	if paused: return "Paused"
	return ""

func _overlay() -> void:
	var plate := Rect2(WELL.x+7,273,WIDTH*CELL-14,144)
	draw_rect(plate, Color("#233136"))
	draw_rect(plate, Color("#8a8271"),false)
	draw_rect(Rect2(plate.position,Vector2(plate.size.x,3)),COPPER)
	var cx := plate.get_center().x
	draw_string(mono,Vector2(plate.position.x,301),"E C H O   W E L L",HORIZONTAL_ALIGNMENT_CENTER,plate.size.x,12,COPPER)
	draw_string(sans,Vector2(plate.position.x,337),_overlay_title(),HORIZONTAL_ALIGNMENT_CENTER,plate.size.x,22,INK)
	if snapshot.is_empty() and failure.is_empty():
		return
	var label := "Enter   ·   Play"
	if not failure.is_empty(): label = "Enter · Reconnect"
	elif snapshot.over: label = "Enter   ·   Try again"
	elif not fresh: label = "Enter   ·   Resume"
	var button := Rect2(cx-83,354,166,43)
	draw_rect(button, INK if hover == "primary" else COPPER)
	draw_string(sans,Vector2(button.position.x,382),label,HORIZONTAL_ALIGNMENT_CENTER,button.size.x,17,BG)

func _right_panel() -> void:
	var x := 732
	_txt(Vector2(x,116),"Score",sans,17,MUTED)
	_txt(Vector2(x,177),"%06d" % int(snapshot.get("score",0)),mono,54,INK)
	_txt(Vector2(x,206),"BEST   %06d" % best,mono,16,COPPER)
	_rule(Vector2(x,227),Vector2(996,227))
	_txt(Vector2(x,263),"Next pair",sans,18,INK)
	var area := Rect2(x,277,264,106)
	draw_rect(area,FACE)
	for i in 2:
		var p := Vector2(x+132,306+i*44)
		draw_rect(Rect2(p-Vector2(20,20),Vector2(40,40)),BG)
		if snapshot.has("next"):
			_stone(p,int(snapshot.next[i]),29)
	for i in 5:
		var off := 7*i
		_rule(Vector2(x+8,area.position.y+9+off),Vector2(x+14,area.position.y+9+off), LINE)
		_rule(Vector2(x+250,area.end.y-9-off),Vector2(x+256,area.end.y-9-off),LINE)
	_txt(Vector2(x,428),"Last echo",sans,17,MUTED)
	var signal_y := 469.0
	var trace := PackedVector2Array()
	for i in 133:
		var t := i / 132.0
		var envelope := exp(-7 * maxf(t-0.18,0.0)) * minf(t/0.16,1)
		var strength := 2.0 if last_wave == 0 else minf(16.0 + last_wave * 4,27.0)
		trace.append(Vector2(x + i*2,signal_y + strength*envelope*sin((t*10.0)*TAU)))
	for i in 9:
		var xp := x + i*33
		_rule(Vector2(xp,444),Vector2(xp,495), Color("#27393a"))
	_rule(Vector2(x,signal_y),Vector2(996,signal_y),LINE)
	draw_polyline(trace,MINT,1.7,true)
	_txt(Vector2(x,519),"No echo yet" if last_wave == 0 else "Wave %d   ·   +%d points" % [last_wave,last_points],sans,17,MINT)
	_rule(Vector2(x,542),Vector2(996,542))
	_txt(Vector2(x,571),"Pairs placed",sans,16,MUTED)
	_txt(Vector2(930,571),"%04d" % int(snapshot.get("placed",0)),mono,20,INK)
	_txt(Vector2(x,601),"Fall interval",sans,16,MUTED)
	_txt(Vector2(906,601),"%.1f s" % (float(snapshot.get("interval",12)) * 0.1),sans,19,INK)

func _key_areas() -> Array[Rect2]:
	var rects: Array[Rect2] = []
	var x := 45.0
	for item in KEYS:
		var rect := Rect2(x,631,item[3],36)
		rects.append(rect)
		x += rect.size.x+8
	return rects

func _footer() -> void:
	_rule(Vector2(42,621),Vector2(998,621))
	var rects := _key_areas()
	for i in KEYS.size():
		var item: Array = KEYS[i]
		if not failure.is_empty() and item[0] != "mute":
			continue
		var rect: Rect2 = rects[i]
		var interactive: bool = _enabled(str(item[0]))
		draw_rect(rect, BG.lightened(0.12) if hover == item[0] and interactive else FACE)
		var cap := Color("#36514e") if interactive else Color("#263537")
		var key_w := 47 if item[1] == "SPACE" else 21
		draw_rect(Rect2(rect.position+Vector2(5,7),Vector2(key_w,22)),cap)
		draw_string(mono,rect.position + Vector2(5,23),item[1],HORIZONTAL_ALIGNMENT_CENTER,key_w,12,INK if interactive else MUTED)
		var label: String = item[2]
		if item[0] == "mute": label = "Muted" if muted else "Sound on"
		_txt(rect.position+Vector2(key_w+11,24),label,sans,14,INK if interactive else MUTED)
	if not failure.is_empty():
		_txt(Vector2(45,654),failure + "  Check the local server and reconnect.",sans,15,COPPER)

func _enabled(action: String) -> bool:
	if action == "mute": return true
	if action in ["pause","new"]: return not snapshot.is_empty() and failure.is_empty()
	return action in legal and not paused and failure.is_empty()

func action_at(point: Vector2) -> String:
	if not _overlay_title().is_empty() and Rect2(440,354,166,43).has_point(point):
		return "primary"
	var rects := _key_areas()
	for i in rects.size():
		if rects[i].has_point(point) and _enabled(KEYS[i][0]):
			return KEYS[i][0]
	return ""
