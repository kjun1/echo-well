extends Control
signal action(id:String,value:String)
var options:Array=[]
var tiles:Array=[]
var runs:Array=[]
var profile:RefCounted
var selected:=0

func _ready() -> void:
	%Depart.pressed.connect(depart)

func bind(s:Dictionary, player_profile:RefCounted) -> void:
	profile=player_profile
	options=s.loadouts.duplicate()
	var preferred:String=str(s.loadout_id)
	options.sort_custom(func(a,b): return a.id==preferred and b.id!=preferred)
	tiles=s.tiles
	runs=s.runs
	%Chart.clear()
	%Chart.add_item(tr("Chart by seed"))
	for run in runs: %Chart.add_item(run.name)
	for child in %List.get_children():
		%List.remove_child(child)
		child.queue_free()
	for i in options.size():
		var b:=Button.new()
		b.custom_minimum_size=Vector2(200,45)
		b.toggle_mode=true
		b.text="[%d]  %s%s" % [i+1,options[i].name,"" if profile.available(options[i]) else tr("  ·  Locked")]
		b.pressed.connect(select.bind(i))
		%List.add_child(b)
	select(0)
	if not %Depart.disabled: %Depart.grab_focus.call_deferred()
	elif not options.is_empty(): %List.get_child(0).grab_focus.call_deferred()

func selected_run() -> String:
	return str(runs[%Chart.selected-1].id) if %Chart.selected > 0 else ""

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
	for relic in v.relics: lines.append("%s: %s" % [relic.name,relic.description])
	lines.append("%s  ·  Match %d" % [v.puzzle_name,v.match_size])
	%Abilities.text="\n".join(lines)
	%DeckTitle.text=v.deck_name
	%Deck.bind(v.deck,tiles)
	%Depart.disabled=not profile.available(v)
	%Depart.text=tr("Set out  ·  Enter") if not %Depart.disabled else tr("Complete %d voyage(s) to unlock this kit") % (int(v.unlock_after_runs) if profile.crew_available(v) else maxi(int(v.hero_unlock_after_runs),int(v.unlock_after_runs)))

func depart() -> void:
	if not %Depart.disabled and selected<options.size():action.emit("depart",options[selected].id)
