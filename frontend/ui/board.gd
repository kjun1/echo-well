@tool
extends Control

const SLIDE_TIME := 0.045
const CLEAR_TIME := 0.27
const RELIC_ART = preload("res://ui/relic_art.gd")
const Chips = preload("res://ui/chips.gd")
var snapshot := {}
var catalog := {}
var trails: Array[Dictionary] = []
var fade := 0.0
var slide := Vector2.ZERO
var slide_left := 0.0

func observe(s: Dictionary, defs: Dictionary, events: Array, reset: bool) -> void:
	var old: Variant = snapshot.get("active")
	if reset:
		trails.clear()
		slide_left = 0
		fade = 0
	elif s.active != null and old != null and s.active.id==old.id:
		var delta := Vector2(old.x-s.active.x,old.y-s.active.y)
		if delta!=Vector2.ZERO:
			slide=delta+slide*(slide_left/SLIDE_TIME)
			slide_left=SLIDE_TIME
	else:
		slide_left=0
	snapshot=s
	catalog=defs
	for event in events:
		if event.type == "locked":
			# Never paint the previous placement's history over a fresh lock.
			trails.clear()
			fade = 0
		elif event.type == "clear":
			var marks := {}
			for i in event.cells.size():
				var at: Array = event.cells[i]
				marks[Vector2i(at[0], at[1])] = int(event.tiles[i])
			trails.append({"marks": marks, "wave": int(event.wave), "relics":[]})
		elif event.type=="effect":
			var relic:=RELIC_ART.source(s.relics,event.source)
			if relic.is_empty():continue
			# Annotate the reported wave, not a locally predicted match or resource.
			for trail in trails:
				if trail.wave==event.wave:
					trail.relics.append({"style":relic.style,"spent":event.kind=="damage"})
	queue_redraw()

func _process(delta: float) -> void:
	if slide_left>0:
		slide_left=maxf(0,slide_left-delta)
		queue_redraw()
	if not trails.is_empty():
		fade+=delta
		if fade>=CLEAR_TIME:
			trails.pop_front()
			fade=0
		queue_redraw()

func _draw() -> void:
	var rows: Array = snapshot.get("board",[])
	var h := rows.size() if not rows.is_empty() else 12
	var w := int(rows[0].size()) if not rows.is_empty() else 6
	var cell := floorf(minf(size.x/w,size.y/h))
	var dim := Vector2(w,h)*cell
	var origin := ((size-dim)*.5).floor()
	draw_rect(Rect2(origin,dim),Color("#112e30"))
	for x in w+1:
		draw_line(origin+Vector2(x*cell,0),origin+Vector2(x*cell,dim.y),Color("#365353"))
	for y in h+1:
		draw_line(origin+Vector2(0,y*cell),origin+Vector2(dim.x,y*cell),Color("#365353"))
	for y in rows.size():
		for x in w:
			var code := int(rows[y][x])
			if code:
				Chips.swatch(self,origin+Vector2(x,y)*cell+Vector2.ONE*2,cell-4,catalog.get(code,{}))
	if not trails.is_empty():
		_draw_seam(trails.front(), origin, cell)
	var active: Variant = snapshot.get("active")
	if active!=null:
		for i in active.tiles.size():
			var tile: Dictionary = catalog.get(int(active.tiles[i]),{})
			var offset := Vector2(i,0) if active.shape == "row" else Vector2(0,i)
			if snapshot.landing_y!=null:
				Chips.swatch(self,origin+(Vector2(active.x,float(snapshot.landing_y))+offset)*cell+Vector2.ONE*4,cell-8,tile,true)
			Chips.swatch(self,origin+(Vector2(active.x,active.y)+offset+slide*(slide_left/SLIDE_TIME))*cell+Vector2.ONE*2,cell-4,tile)

# Connect only cells the runtime actually cleared. Showing the shape briefly makes
# an elbow readable even after the settled tiles have fallen into its place.
func _draw_seam(trail: Dictionary, origin: Vector2, cell: float) -> void:
	var marks: Dictionary = trail.marks
	var progress := clampf(fade / CLEAR_TIME, 0.0, 1.0)
	var retract := smoothstep(0.38, 1.0, progress)
	for at: Vector2i in marks:
		var tile: Dictionary = catalog.get(marks[at], {})
		var dye := Color(str(tile.get("color", "#f3f0df")))
		dye.a = 1.0 - progress * progress
		var center := origin + (Vector2(at) + Vector2.ONE * .5) * cell
		var radius := cell * lerpf(.10, .035, progress)
		draw_circle(center, radius, dye, true, -1, true)
		for direction: Vector2i in [Vector2i.RIGHT, Vector2i.DOWN]:
			if marks.get(at + direction, -1) != marks[at]:
				continue
			var reach := Vector2(direction) * cell
			var half := reach * (.5 - .43 * retract)
			draw_line(center, center + half, dye, 2.6, true)
			draw_line(center + reach - half, center + reach, dye, 2.6, true)
			if int(trail.wave) > 1:
				var offset := reach.orthogonal() * .09
				draw_line(center + offset + reach * .26, center + offset + reach * .74, dye, 1.5, true)
	for i in trail.relics.size():
		var relic:Dictionary=trail.relics[i]
		var first:Vector2i=marks.keys()[0]
		var edge:bool=relic.style=="edge"
		var center:=origin+(Vector2(first)+Vector2(.5,.5))*cell
		var travel:=Vector2(0,-1) if edge else Vector2(.5,-.6)
		var side:=cell*(.64 if relic.spent else .49)
		var pos:Vector2=center+travel*progress*cell*.42-Vector2.ONE*side*.5+Vector2.RIGHT*i*cell*.42
		pos=pos.clamp(origin,origin+size-Vector2.ONE*side)
		draw_texture_rect(RELIC_ART.emblem(relic.style),Rect2(pos,Vector2.ONE*side),false,Color(1,1,1,1-progress*.6))
