extends Control
## Buttons sit on a directed map. Coordinates describe the display, not travel eligibility.

signal selected(id: String)
const ART=preload("res://journey/route_art.gd")
const CARD:=Vector2(148,80)
var nodes: Array=[]
var buttons: Dictionary={}
var columns: Dictionary={}
var chosen := ""
var current := ""

func bind(stops:Array, from:Variant) -> void:
	nodes=stops
	current=str(from) if from!=null else ""
	for child in get_children():
		remove_child(child)
		child.queue_free()
	buttons.clear()
	columns.clear()
	for n in nodes: columns[n.id]=0
	# The authored route is acyclic. Longest distance keeps detours between their two ends.
	for pass_index in nodes.size():
		var changed:=false
		for n in nodes:
			for next in n.next:
				var depth:=int(columns[n.id])+1
				if int(columns[next])<depth:
					columns[next]=depth
					changed=true
		if not changed:break
	for n in nodes:
		var card:=Button.new()
		card.name=n.id
		card.tooltip_text=n.description
		card.custom_minimum_size=CARD
		card.size=CARD
		card.focus_mode=Control.FOCUS_NONE
		card.accessibility_name=n.name+" / "+n.kind
		card.pressed.connect(selected.emit.bind(n.id))
		add_child(card)
		var box:=VBoxContainer.new()
		box.mouse_filter=Control.MOUSE_FILTER_IGNORE
		box.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
		box.offset_left=7
		box.offset_right=-7
		box.alignment=BoxContainer.ALIGNMENT_CENTER
		box.add_theme_constant_override("separation",1)
		card.add_child(box)
		var row:=HBoxContainer.new()
		row.alignment=BoxContainer.ALIGNMENT_CENTER
		row.mouse_filter=Control.MOUSE_FILTER_IGNORE
		box.add_child(row)
		var icon:=TextureRect.new()
		icon.mouse_filter=Control.MOUSE_FILTER_IGNORE
		icon.texture=ART.ICONS.get(n.kind)
		icon.custom_minimum_size=Vector2(25,25)
		icon.expand_mode=TextureRect.EXPAND_IGNORE_SIZE
		icon.stretch_mode=TextureRect.STRETCH_KEEP_ASPECT_CENTERED
		row.add_child(icon)
		var kind:=Label.new()
		kind.theme_type_variation=&"KickerLight"
		kind.text=str(n.kind).to_upper()
		row.add_child(kind)
		var title:=Label.new()
		title.text=n.name
		title.theme_type_variation=&"OnDark"
		title.add_theme_font_size_override("font_size",14)
		title.horizontal_alignment=HORIZONTAL_ALIGNMENT_CENTER
		title.autowrap_mode=TextServer.AUTOWRAP_WORD_SMART
		box.add_child(title)
		var state:=Label.new()
		state.text="HERE" if n.id==current else ("VISITED" if n.visited else ("OPEN" if n.available else ("AHEAD" if n.reachable else "BYPASSED")))
		state.theme_type_variation=&"KickerLight"
		state.add_theme_font_size_override("font_size",10)
		state.horizontal_alignment=HORIZONTAL_ALIGNMENT_CENTER
		box.add_child(state)
		buttons[n.id]=card
	_layout()

func highlight(id:String) -> void:
	chosen=id
	_layout()

func _notification(what:int) -> void:
	if what==NOTIFICATION_RESIZED and is_node_ready(): _layout()

func _layout() -> void:
	if buttons.is_empty():return
	var levels:Dictionary={}
	var last:=0
	for n in nodes:
		var d:=int(columns[n.id])
		if not levels.has(d):levels[d]=[]
		levels[d].append(n)
		last=maxi(last,d)
	var w:=minf(CARD.x,maxf(94.0,(size.x-36.0)/(last+1)-9))
	for d in levels:
		var layer:Array=levels[d]
		for i in layer.size():
			var n:Dictionary=layer[i]
			var b:Button=buttons[n.id]
			b.custom_minimum_size=Vector2(w,CARD.y)
			b.size=b.custom_minimum_size
			b.position=Vector2(12+(size.x-w-24)*int(d)/maxi(last,1),size.y*(i+1)/(layer.size()+1)-b.size.y*.5).round()
			b.modulate=Color.WHITE if n.available or n.id==chosen or n.id==current else Color(.76,.80,.74)
	queue_redraw()

func _draw() -> void:
	for node in nodes:
		if not buttons.has(node.id): continue
		var card:Button=buttons[node.id]
		var start:=card.position+Vector2(card.size.x,card.size.y*.5)
		for id in node.next:
			var next:Button=buttons[id]
			var finish:=next.position+Vector2(0,next.size.y*.5)
			var color := Color("#bc573d") if node.id==current and id==chosen else Color("#8c9c93")
			if int(columns[id]) - int(columns[node.id]) > 1:
				# A shortcut skips an entire column. Draw it below the cards, not through a fight.
				var y := size.y - 12.0 - 11.0 * (int(columns[node.id]) % 2)
				var a := card.position + card.size * Vector2(.6, 1)
				var b := next.position + next.size * Vector2(.4, 1)
				var path := PackedVector2Array([a, Vector2(a.x+12,y), Vector2(b.x-12,y), b])
				draw_polyline(path,color,2.0,true)
			else:
				var dx := Vector2((finish.x-start.x)*.42,0)
				var path := PackedVector2Array()
				for sample in 21:
					path.append(start.bezier_interpolate(start+dx,finish-dx,finish,sample/20.0))
				draw_polyline(path,color,2.0,true)
	if buttons.has(chosen):
		var focus:Button=buttons[chosen]
		draw_rect(focus.get_rect().grow(3),Color("#df664b"),false,3)
