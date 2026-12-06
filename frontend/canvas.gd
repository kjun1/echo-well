extends Node2D
## Shared graphic vocabulary for the loom, route and battle view.

const PAPER := Color("#f3f0df")
const MIST := Color("#e3e7dc")
const INK := Color("#183833")
const DEEP := Color("#102c2d")
const QUIET := Color("#4d665f")
const LINE := Color("#a2ada0")
const HOT := Color("#e75a3e")
const LIME := Color("#cced75")
const BLOOM := Color("#c8b7ea")
const TINTS := [PAPER,Color("#fd886c"),LIME,BLOOM]
const SIGILS := ["", "Cut", "Fold", "Bloom"]
var body_font: Font = ThemeDB.fallback_font
var display := SystemFont.new()
var mono := SystemFont.new()

func _ready() -> void:
	display.font_names = PackedStringArray(["Archivo Black","Liberation Sans","Arial"])
	display.font_weight = 900
	display.font_italic = true
	mono.font_names = PackedStringArray(["IBM Plex Mono","Liberation Mono","Consolas"])

func box(r: Rect2, fill: Color, border := Color.TRANSPARENT, thickness := 1.0) -> void:
	draw_rect(r,fill)
	if border.a > 0:
		draw_rect(r,border,false,thickness)

func text_at(p: Vector2, text: String, px: int, tint := INK, face: Font = null, width := -1.0, align := HORIZONTAL_ALIGNMENT_LEFT) -> void:
	draw_string(face if face else body_font, p, text, align, width, px, tint)

func line(a: Vector2,b: Vector2,color := LINE,thick := 1.0) -> void:
	draw_line(a,b,color,thick,true)

func poly(points: Array, tint: Color) -> void:
	draw_colored_polygon(PackedVector2Array(points),tint)

func sigil(center: Vector2, id: int, radius: float, color := INK) -> void:
	match id:
		1:
			poly([center+Vector2(-.85,.70)*radius,center+Vector2(-.34,.76)*radius,center+Vector2(.73,-.77)*radius,center+Vector2(.30,-.74)*radius],color)
			poly([center+Vector2(-.10,.80)*radius,center+Vector2(.28,.75)*radius,center+Vector2(.88,-.18)*radius,center+Vector2(.52,-.20)*radius],color)
		2:
			poly([center+Vector2(-.95,.72)*radius,center+Vector2(-.22,-.76)*radius,center+Vector2(.24,.14)*radius,center+Vector2(.60,-.56)*radius,center+Vector2(.98,.68)*radius],color)
		3:
			for v in [Vector2.LEFT,Vector2.UP,Vector2.RIGHT,Vector2.DOWN]:
				draw_circle(center+v*radius*.49,radius*.43,color,true,-1,true)
			draw_circle(center,radius*.37,color)

func swatch(p: Vector2, size_px: float, id: int) -> void:
	var r := Rect2(p,Vector2.ONE*size_px)
	box(r,TINTS[id])
	poly([r.position, r.position+Vector2(size_px*.21,0), r.position+Vector2(0,size_px*.21)],Color(1,1,1,.45))
	poly([r.end, r.end-Vector2(size_px*.29,0), r.end-Vector2(0,size_px*.29)],Color(INK,.22))
	sigil(r.get_center(),id,size_px*.32)
