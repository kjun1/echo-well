@tool
extends Control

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
			slide=delta
			slide_left=.07
	else:
		slide_left=0
	snapshot=s
	catalog=defs
	for event in events:
		if event.type=="clear":
			trails.append(event)
	queue_redraw()

func _process(delta: float) -> void:
	if slide_left>0:
		slide_left=maxf(0,slide_left-delta)
		queue_redraw()
	if not trails.is_empty():
		fade+=delta
		if fade>=.23:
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
	var active: Variant = snapshot.get("active")
	if active!=null:
		for i in active.tiles.size():
			var tile: Dictionary = catalog.get(int(active.tiles[i]),{})
			if snapshot.landing_y!=null:
				Chips.swatch(self,origin+Vector2(active.x,float(snapshot.landing_y)+i)*cell+Vector2.ONE*4,cell-8,tile,true)
			Chips.swatch(self,origin+(Vector2(active.x,active.y+i)+slide*(slide_left/.07))*cell+Vector2.ONE*2,cell-4,tile)
	if not trails.is_empty():
		var wave: Dictionary=trails.front()
		for i in wave.cells.size():
			var c: Array=wave.cells[i]
			var data: Dictionary=catalog.get(int(wave.tiles[i]),{})
			var p:=origin+Vector2(c[0]+.5,c[1]+.5)*cell
			draw_arc(p,cell*(.17+.37*fade/.23),0,TAU,28,Color(Color(str(data.get("color","#f3f0df"))),1-fade/.23),2,true)
