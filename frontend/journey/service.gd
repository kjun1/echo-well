extends Control
signal action(id:String,value:String)
const ART=preload("res://journey/route_art.gd")
var choices:Array=[]
func bind(s:Dictionary) -> void:
	choices=s.visit_choices
	var node:=ART.location(s)
	%Icon.texture=ART.ICONS.get(s.phase)
	%Place.text=node.get("name","Stop")
	%Kind.text=str(s.phase).to_upper()
	%Wallet.text="%d / %d HP    ·    %d coins" % [s.hp,s.max_hp,s.coins]
	%Story.text=node.get("description","")
	for old in %Choices.get_children():
		%Choices.remove_child(old)
		old.queue_free()
	for i in choices.size():
		var c:Dictionary=choices[i]
		var b:=Button.new()
		b.name=c.id
		b.alignment=HORIZONTAL_ALIGNMENT_LEFT
		b.autowrap_mode=TextServer.AUTOWRAP_WORD_SMART
		b.custom_minimum_size=Vector2(0,64)
		var facts:=PackedStringArray()
		if c.cost>0: facts.append("%d coins" % c.cost)
		if c.hp_cost>0:facts.append("Pay %d HP" % c.hp_cost)
		if c.heal>0:facts.append("Recover %d HP" % c.heal)
		if c.coins>0:facts.append("Gain %d coins" % c.coins)
		if c.offer!=null: facts.append("%d → %d entries" % [s.deck.size(),c.offer.deck_after.size()])
		var terms:="  /  "+", ".join(facts) if not facts.is_empty() else ""
		b.text="[%d]  %s%s%s\n%s" % [i+1,c.name,terms,"   ·   Sold" if c.purchased else ("   ·   Unavailable" if not c.enabled else ""),c.description]
		b.disabled=not c.enabled
		b.pressed.connect(select_by_number.bind(i))
		%Choices.add_child(b)
	for button in %Choices.get_children():
		if not button.disabled:
			button.grab_focus.call_deferred()
			break

func select_by_number(index:int) -> void:
	if index>=0 and index<choices.size() and choices[index].enabled:action.emit("visit",choices[index].id)
