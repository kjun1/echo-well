@tool
extends Control
## Sigils are original geometry shared by deck chips and board tiles.

@export var example: Array[int] = [1, 2]
@export var stacked := false
var shown: Array = []
var catalog := {}
const DEMO := {1:{"color":"#fd886c","icon":"slash"},2:{"color":"#cced75","icon":"chevron"},3:{"color":"#c8b7ea","icon":"rosette"}}
const INK := Color("#183833")

func bind(tiles: Array, definitions: Dictionary) -> void:
	shown = tiles
	catalog = definitions
	queue_redraw()

static func swatch(canvas: CanvasItem, p: Vector2, side: float, data: Dictionary, ghost := false) -> void:
	var ink := Color(str(data.get("color", "#dedcbd")))
	if ghost:
		canvas.draw_rect(Rect2(p,Vector2.ONE*side),Color(ink,.76),false,1.6)
	else:
		canvas.draw_rect(Rect2(p,Vector2.ONE*side),ink)
		canvas.draw_colored_polygon(PackedVector2Array([p,p+Vector2(side*.22,0),p+Vector2(0,side*.22)]),Color(1,1,1,.47))
		var end := p + Vector2.ONE*side
		canvas.draw_colored_polygon(PackedVector2Array([end,end-Vector2(side*.26,0),end-Vector2(0,side*.26)]),Color(INK,.27))
	var c := p+Vector2.ONE*side*.5
	var r := side*(.17 if ghost else .33)
	var dye := ink if ghost else INK
	match data.get("icon"):
		"slash":
			for i in 2:
				var b := c+Vector2((i-.5)*r*.62,0)
				canvas.draw_line(b+Vector2(-.55,.66)*r,b+Vector2(.55,-.66)*r,dye,maxf(1.0,r*.30),true)
		"chevron":
			canvas.draw_colored_polygon(PackedVector2Array([c+Vector2(-1,.67)*r,c+Vector2(-.20,-.85)*r,c+Vector2(.26,.12)*r,c+Vector2(.60,-.60)*r,c+Vector2(1,.67)*r]),dye)
		"diamond":
			canvas.draw_colored_polygon(PackedVector2Array([c+Vector2.UP*r,c+Vector2.RIGHT*r,c+Vector2.DOWN*r,c+Vector2.LEFT*r]),dye)
		"rosette":
			for arm in [Vector2.UP,Vector2.DOWN,Vector2.RIGHT,Vector2.LEFT]:
				canvas.draw_circle(c+arm*r*.49,r*.49,dye,true,-1,true)
		_:
			canvas.draw_circle(c,r*.6,dye,true,-1,true)

func _draw() -> void:
	var data: Array = example if Engine.is_editor_hint() else shown
	var defs := DEMO if Engine.is_editor_hint() else catalog
	if data.is_empty():
		return
	var side := minf(size.x, (size.y-2*(data.size()-1))/data.size()) if stacked else minf(size.y,(size.x-2*(data.size()-1))/data.size())
	for i in data.size():
		var p := Vector2(0,i*(side+2)) if stacked else Vector2(i*(side+2),0)
		swatch(self,p,side,defs.get(int(data[i]),{}))
