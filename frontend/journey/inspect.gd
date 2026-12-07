extends Control
signal action(id:String,value:String)
func _ready()->void: %Back.pressed.connect(action.emit.bind("back",""))
func bind(s:Dictionary)->void:
	%Name.text=s.deck_name+"   ·   %d entries" % s.deck.size()
	%Vitals.text="%s   /   %d of %d HP   /   %d coins" % [s.hero_name,s.hp,s.max_hp,s.coins]
	%Deck.bind(s.deck,s.tiles)
	var abilities:=PackedStringArray()
	for ability in s.abilities: abilities.append("%s  /  %s" % [ability.name,ability.description])
	%Abilities.text="\n\n".join(abilities)
	var relics:=PackedStringArray()
	for relic in s.relics:relics.append("%s  /  %s" % [relic.name,relic.description])
	%Relics.text="\n\n".join(relics) if not relics.is_empty() else "No relics yet. Victories can offer one at camp."
