extends Control
signal action(id:String,value:String)
func _ready()->void:
	for pair in [[%Retry,"retry"],[%Title,"title"],[%Quit,"quit"]]:pair[0].pressed.connect(action.emit.bind(pair[1],""))
func bind(s:Dictionary)->void:
	var won:bool=s.phase=="won"
	%State.text="The flock is home" if won else "The crossing ended"
	%Outcome.text="%s brought the flock past %s." % [s.hero_name,s.enemy] if won else ("%s ran out of HP." % s.hero_name if s.hp<=0 else "The next pair could not enter the well.")
	%Performer.equip(s.hero_actor,Color(str(s.hero_tint)))
	%Performer.act("win" if won else "lose",true)
	%Stats.text="%s   /   %d HP   /   %d coins" % [s.hero_name,s.hp,s.coins]
	var rows:=PackedStringArray()
	for fight in s.summary: rows.append("%s  ·  %s  ·  %d locks  ·  %d HP" % [fight.enemy,"Passed" if fight.won else "Lost",fight.placed,fight.hp])
	%Fights.text="\n".join(rows)
	var visits:=PackedStringArray()
	for n in s.map_nodes:
		if n.visited and n.kind in ["rest","shop","event"]:visits.append(n.name)
	%Stops.text="Visited: "+", ".join(visits) if not visits.is_empty() else ""
	%Retry.grab_focus.call_deferred()
