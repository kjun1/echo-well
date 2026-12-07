extends Control

signal command_requested(action: String)
signal hold_changed(action: String, pressed: bool)

const OFFER = preload("res://ui/offer.tscn")
const RELIC_ART = preload("res://ui/relic_art.gd")
const CHIPS = preload("res://ui/chips.gd")
var state := {}
var legal := []
var fresh := true
var paused := true
var muted := false
var offline := ""
var end_reason := ""
var tile_defs := {}
var buttons := {}
@onready var arena = %Arena

func _ready() -> void:
	arena.finish_revealed.connect(refresh_menu)
	buttons={"left":%Left,"right":%Right,"flip":%Flip,"soft_drop":%Lower,"hard_drop":%Lock,"pause":%Pause,"new":%New,"mute":%Mute}
	for action in buttons:
		if action in ["left","right","soft_drop"]:
			buttons[action].button_down.connect(hold_changed.emit.bind(action,true))
			buttons[action].button_up.connect(hold_changed.emit.bind(action,false))
		else:
			buttons[action].action_mode=BaseButton.ACTION_MODE_BUTTON_PRESS
			buttons[action].pressed.connect(command_requested.emit.bind(action))
	%Primary.pressed.connect(command_requested.emit.bind("primary"))
	%Again.pressed.connect(command_requested.emit.bind("primary"))
	refresh_menu()

func phase() -> String:
	return state.get("phase","")

func _remove_children(parent:Node) -> void:
	for node in parent.get_children():
		parent.remove_child(node)
		node.queue_free()

func _sigil_strip(parent:Control, codes:Array, extent:Vector2) -> void:
	var chip=CHIPS.new()
	chip.custom_minimum_size=extent
	chip.mouse_filter=Control.MOUSE_FILTER_IGNORE
	parent.add_child(chip)
	chip.bind(codes,tile_defs)

func _set_catalog(entries:Array) -> void:
	tile_defs.clear()
	_remove_children(%Legend)
	for def in entries:
		tile_defs[int(def.code)]=def
		if def.id=="fold":
			for swatch in %Corner.get_children():
				if swatch.has_method("bind"):
					swatch.bind([def.code], tile_defs)
		var row:=HBoxContainer.new()
		%Legend.add_child(row)
		_sigil_strip(row,[def.code],Vector2(18,18))
		var label:=Label.new()
		label.theme_type_variation=&"Note"
		label.text="%s  ·  %s" % [def.name,def.verb]
		row.add_child(label)

func _deck(entries:Array) -> void:
	_remove_children(%Inventory)
	for entry in entries:
		var row:=HBoxContainer.new()
		row.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		row.add_theme_constant_override("separation",5)
		%Inventory.add_child(row)
		var id:=Label.new()
		id.theme_type_variation=&"Kicker"
		id.text="%02d" % int(entry.id)
		row.add_child(id)
		_sigil_strip(row,entry.tiles,Vector2(49,23))
		var stitch:=HSeparator.new()
		stitch.size_flags_horizontal=Control.SIZE_EXPAND_FILL
		row.add_child(stitch)

func _route(s:Dictionary) -> void:
	_remove_children(%RouteDots)
	for n in int(s.front_count):
		var dot:=ColorRect.new()
		dot.custom_minimum_size=Vector2(26,5)
		dot.color=Color("#ed7957") if n+1==s.battle else (Color("#cdeb85") if n+1<s.battle else Color("#577069"))
		%RouteDots.add_child(dot)
	%RouteCounter.text="%02d / %02d" % [s.battle,s.front_count]
	%Location.text=s.stage_name
	%CorridorNo.text=tr("WIND CORRIDOR  /  %02d") % s.battle
	%HeroName.text=s.hero_name
	%EnemyName.text=s.enemy

func _vitals(s:Dictionary) -> void:
	%HeroBar.max_value=s.max_hp
	%HeroBar.value=s.hp
	%EnemyBar.max_value=s.enemy_max_hp
	%EnemyBar.value=s.enemy_hp
	%HeroHealth.text="%d / %d HP" % [s.hp,s.max_hp]
	%EnemyHealth.text="%d / %d HP" % [s.enemy_hp,s.enemy_max_hp]
	%Guard.text=tr("GUARD %d") % s.guard
	%Intent.text=s.intent.name
	var count:=int(s.intent.in_pairs)
	var threat:bool=s.phase=="playing" and count==1
	%IntentHead.text=tr("STRIKE_DUE") if threat else tr("INTENT")
	%Forecast.theme_type_variation=&"ThreatPanel" if threat else &"InkPanel"
	var timing:=tr("NEXT LOCK") if count==1 else tr("IN %d LOCKS") % count
	%Timing.text=tr("%d DMG  /  %s") % [s.intent.damage,timing] if s.phase=="playing" else tr("RESOLVED")
	var banked: bool=s.catch_ready
	%CatchState.text=tr("CATCH_READY") if banked else tr("CATCH_EMPTY")
	%Build.theme_type_variation=&"LimePanel" if banked else &"PaperPanel"
	if s.intent.cut_interrupt:
		%Interrupt.text=tr("FREE_INTERRUPT_NOW") if count==1 else tr("FREE_INTERRUPT_LATER")
	elif banked:
		%Interrupt.text=tr("PARRY_NOW") if count==1 else tr("PARRY_LATER")
	else:
		%Interrupt.text=tr("IMPACT_NOW") if count==1 else ""
	%CatchHint.text=tr("CATCH_BANK_HINT")
	if banked:
		%CatchHint.text=tr("CATCH_FREE_HINT") if s.intent.cut_interrupt else (tr("CATCH_DUE_HINT") if count==1 else tr("CATCH_NEXT_HINT"))

func _relic_panel(s: Dictionary) -> void:
	if s.relics.is_empty(): return
	var core: Dictionary=s.relics[0]
	var upgraded: Dictionary={}
	for owned in s.relics:
		if RELIC_ART.is_core(owned.id): core=owned
		else: upgraded=owned
	var banked: bool=s.edge_ready if core.id=="seam_ripper" else s.dew_ready
	%RelicIcon.texture=RELIC_ART.emblem(core.id)
	%RelicName.text=str(core.name).to_upper()
	%RelicCharge.text=tr("RELIC_BANKED" if banked else "RELIC_EMPTY") % core.bank
	%RelicHint.text=core.description
	%RelicUpgrade.visible=not upgraded.is_empty()
	if not upgraded.is_empty(): %RelicUpgrade.text="%s: %s" % [upgraded.name,upgraded.description]
	%RelicRack.theme_type_variation=&"LimePanel" if banked else &"MistPanel"

func _update_offers(s:Dictionary) -> void:
	_remove_children(%Offers)
	for i in s.offers.size():
		var button=OFFER.instantiate()
		%Offers.add_child(button)
		button.bind(i,s.offers[i],s.deck,tile_defs)
		button.pressed.connect(command_requested.emit.bind("pick:%d" % i))

func observe(s: Dictionary, moves: Array, events: Array, reset_view: bool, reconnecting:=false) -> void:
	var first:=state.is_empty() or reset_view
	var new_catalog:bool=first or s.tiles!=state.tiles
	if new_catalog:
		_set_catalog(s.tiles)
	if new_catalog or s.deck!=state.deck:
		_deck(s.deck)
	if first or s.stage_id!=state.stage_id or s.front_count!=state.front_count:
		_route(s)
		var descriptions:=PackedStringArray()
		for ability in s.abilities:
			if ability.id=="thread_catch":
				%CatchTitle.text=str(ability.name).to_upper()
			else:
				descriptions.append("%s: %s" % [ability.name,ability.description])
		%AbilityText.text="\n".join(descriptions)
	if first or s.phase!=state.phase or s.offers!=state.offers:
		_update_offers(s)
	if first:
		end_reason=""
	for e in events:
		if e.type=="battle_end": end_reason=e.reason
	state=s
	legal=moves
	%Board.observe(s,tile_defs,events,reset_view)
	arena.observe(s,events,reset_view,reconnecting)
	_vitals(s)
	_relic_panel(s)
	%Locks.text=tr("LOCKS %02d") % s.placed
	%DeckStats.text=tr("%d entries · %d undrawn") % [s.deck.size(),s.remaining]
	var tiles: Array=[] if s.next==null else s.next.tiles
	%NextIcons.bind(tiles,tile_defs)
	var names:=PackedStringArray()
	for code in tiles: names.append(tile_defs[int(code)].name)
	%NextName.text="\n".join(names)
	refresh_menu()

func refresh_menu() -> void:
	var rest:bool=offline.is_empty() and not arena.ending() and phase() in ["reward","won","lost"]
	%RestStop.visible=rest
	%Build.visible=not rest
	%Forecast.visible=not rest
	%RelicRack.visible=not rest and not state.get("relics",[]).is_empty()
	%Arena.custom_minimum_size.y=(101 if state.get("offers",[]).size()>3 else 140) if rest else 226
	%MenuHolder.visible=not offline.is_empty() or state.is_empty() or (phase()=="playing" and (fresh or paused))
	var retry:=not offline.is_empty()
	%Primary.visible=retry or not state.is_empty()
	if retry:
		%MenuTitle.text=tr("MENU_OFFLINE")
		%MenuCopy.text=offline+" "+tr("MENU_RECONNECT_HINT")
		%Primary.text=tr("MENU_RECONNECT")
	elif state.is_empty():
		%MenuTitle.text=tr("MENU_CONNECTING")
		%MenuCopy.text=tr("MENU_OPENING")
	else:
		%MenuTitle.text=tr("MENU_SET_OUT_TITLE") if fresh else tr("MENU_PAUSED_TITLE")
		%MenuCopy.text=tr("MENU_SET_OUT_HINT") if fresh else tr("MENU_PAUSED_HINT")
		%Primary.text=tr("MENU_SET_OUT") if fresh else tr("MENU_RESUME")
	for action in buttons:
		var enabled:bool=not state.is_empty() and offline.is_empty()
		if action=="mute": enabled=true
		elif action=="pause": enabled=enabled and phase()=="playing" and not fresh
		elif action!="new": enabled=enabled and phase()=="playing" and not paused and action in legal
		buttons[action].disabled=not enabled
	%Mute.text=tr("M  ·  Muted") if muted else tr("M  ·  Sound")
	if not rest: return
	var edit:=phase()=="reward"
	%CampTag.text=tr("CORRIDOR %02d   /   %s") % [state.battle,tr("CLEAR") if phase()!="lost" else tr("LOST")]
	%CampTitle.text=tr("CAMP_DECK") if edit else (tr("CAMP_COMPLETE") if phase()=="won" else tr("CAMP_LOST"))
	%CampNote.text=tr("CAMP_CHOICE_HINT") if edit else (tr("The drop field filled before the passage opened.") if end_reason=="entrance_blocked" else tr("The crossing has ended."))
	%Again.visible=not edit
	%Results.visible=not edit
	%Offers.visible=edit
	if not edit:
		var lines:=PackedStringArray()
		for result in state.summary:
			lines.append("%02d    %s    ·    %d locks    ·    %d HP    ·    %s" % [result.battle,result.enemy,result.placed,result.hp,tr("Passed") if result.won else tr("Lost")])
		%Results.text="\n\n".join(lines)

func offer_button(index:int) -> Button:
	return %Offers.get_child(index)
