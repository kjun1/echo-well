@tool
extends Control
## Procedural cloud cloth stays behind the editable platforms and character nodes.

var elapsed := 0.0
var stage_key := "shoal"
## Each gradient sets the sky, horizon and distant land independently of the enemy rig.
@export var default_sky: Gradient
@export var stage_skies: Dictionary[String, Gradient] = {}

func _process(delta: float) -> void:
	if not Engine.is_editor_hint():
		elapsed+=delta
		queue_redraw()

func _draw() -> void:
	var w:=size.x
	var h:=size.y
	var colors: Gradient = stage_skies.get(stage_key, default_sky)
	if not colors or w <= 0 or h <= 0:
		return
	var sky := colors.sample(0)
	var horizon := colors.sample(0.5)
	var palette := colors.sample(1)
	draw_polygon(PackedVector2Array([Vector2.ZERO,Vector2(w,0),size,Vector2(0,h)]),PackedColorArray([sky,sky,horizon,horizon]))
	var offset:=float(posmod(stage_key.hash(),100))/100.0
	draw_circle(Vector2(w*(.63+.18*offset),h*.27),h*.15,Color(horizon,.86),true,-1,true)
	for k in 3:
		var pts:=PackedVector2Array([Vector2(0,h)])
		for j in 20:
			var x:=w*j/19.0
			var y:=h*(.61+k*.09)+h*.046*sin(j*.72+offset*5+k)+h*.023*cos(j*1.69-k)
			pts.append(Vector2(x,y))
		pts.append(size)
		draw_colored_polygon(pts,horizon.lerp(palette,.25+k*.19))
	for i in 10:
		var x:=fmod(i*103.0+elapsed*(3+i%2),w+30)-15
		var y:=h*(.22+.13*sin(i+offset))+sin(elapsed+i)*2
		var wing:=3.4+sin(elapsed*1.3+i)*2
		draw_colored_polygon(PackedVector2Array([Vector2(x-7,y-wing),Vector2(x,y),Vector2(x+8,y-wing-1),Vector2(x+1,y+3)]),Color(palette,.72))
