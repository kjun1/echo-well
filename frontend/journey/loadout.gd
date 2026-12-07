extends Control
signal action(id:String,value:String)
var options:Array=[]
var tiles:Array=[]
var selected:=0
func _ready() -> void:
	%Depart.pressed.connect(depart)
func bind(s:Dictionary) -> void:
	options=s.get("loadouts",[]).duplicate()
	var preferred:String=str(s.get("loadout_id",""))
	options.sort_custom(func(a,b): return a.id==preferred and b.id!=preferred)
	tiles=s.get("tiles",[])
	for child in %List.get_children():
		%List.remove_child(child)
		child.queue_free()
	for i in options.size():
		var b:=Button.new()
		b.custom_minimum_size=Vector2(200,45)
		b.toggle_mode=true
		b.text="[%d]  %s" % [i+1,options[i].hero_name]
		b.pressed.connect(select.bind(i))
		%List.add_child(b)
	select(0)
func select(index:int) -> void:
	if index<0 or index>=options.size():return
	selected=index
	for i in options.size(): %List.get_child(i).set_pressed_no_signal(i==selected)
	var v:Dictionary=options[selected]
	%Performer.equip(v.hero_actor,Color(str(v.hero_tint)))
	%Performer.play("idle")
	%Hero.text=str(v.hero_name)
	%Stats.text=tr("%d max HP   /   guard cap %d   /   %d coins") % [v.max_hp,v.guard_cap,v.start_coins]
	%Description.text=v.description
	var lines:=PackedStringArray()
	for trait_info in v.abilities: lines.append("%s: %s" % [trait_info.name,trait_info.description])
	%Abilities.text="\n".join(lines)
	%DeckTitle.text=v.deck_name
	%Deck.bind(v.deck,tiles)
func depart() -> void:
	if selected<options.size():action.emit("depart",options[selected].id)
