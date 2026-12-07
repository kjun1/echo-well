extends Control
signal action(id:String,value:String)
const ART=preload("res://journey/route_art.gd")
var state:Dictionary={}
var open:Array=[]
var selection:Dictionary={}

func _ready() -> void:
	%Graph.selected.connect(_select)
	%Travel.pressed.connect(travel)

func bind(s:Dictionary) -> void:
	state=s
	%ChartTitle.text=s.run_name
	open=s.map_nodes.filter(func(n):return n.available)
	%Stats.text="%s   /   %d of %d HP   /   %d coins" % [s.hero_name,s.hp,s.max_hp,s.coins]
	%Last.text="Select a stop on a connected route. Choosing a fork leaves the other branch behind."
	var loc:=ART.location(s)
	if not loc.is_empty():
		%Last.text="Departing "+str(loc.name)+". Select a connected stop."
		if not s.visit_log.is_empty() and s.visit_log.back().node==loc.id:
			var visit:Dictionary=s.visit_log.back()
			var receipt := PackedStringArray([str(visit.name)])
			if visit.hp_delta: receipt.append("%+d HP" % visit.hp_delta)
			if visit.coin_delta: receipt.append("%+d coins" % visit.coin_delta)
			if visit.deck_edit != null: receipt.append(visit.deck_edit)
			%Last.text = "  ·  ".join(receipt)
	%Graph.bind(s.map_nodes,s.node_id)
	_select(open[0].id if not open.is_empty() else s.map_nodes[0].id)

func _select(id:String) -> void:
	for n in state.map_nodes:
		if n.id==id:
			selection=n
			break
	%Graph.highlight(id)
	var number:=open.find(selection)
	%Destination.text=("[%d]  " % (number+1) if number>=0 else "")+str(selection.name)
	%Detail.text=str(selection.description)+("  ·  Win %d coins." % selection.coins if selection.coins>0 else "")
	%Travel.disabled=not selection.available

func select_by_number(index:int) -> void:
	if index>=0 and index<open.size(): _select(open[index].id)

func travel() -> void:
	if not selection.is_empty() and selection.available:action.emit("travel",selection.id)
