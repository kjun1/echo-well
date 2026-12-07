extends Button
## One row compares the actual deck delta with a distinct relic or upgrade grant.

const RELIC_ART = preload("res://ui/relic_art.gd")

func bind(slot: int, offer: Dictionary, deck: Array, catalog: Dictionary) -> void:
	var grant: Variant=offer.grant
	var changes: bool=deck!=offer.deck_after
	var category:=tr("SUPPLY")
	if grant!=null:
		category=tr("SUPPLY + RELIC") if changes else tr("RELIC UPGRADE")
	%Index.text="[%d]   %s" % [slot+1,category] if slot < 4 else category
	%Name.text=offer.name
	%Description.text=offer.description if grant==null else grant.description
	%Emblem.visible=grant!=null
	if grant!=null: %Emblem.texture=RELIC_ART.emblem(grant.style)
	%Count.text=tr("%d → %d entries") % [deck.size(),offer.deck_after.size()] if changes else tr("Deck unchanged")
	%Change.visible=changes
	if not changes: return
	var originals: Dictionary={}
	for entry in deck:
		originals[int(entry.id)]=entry
	var former: Array=[]
	var replacement: Array=[]
	for entry in offer.deck_after:
		var old: Variant=originals.get(int(entry.id))
		if old==null or entry!=old:
			former=[] if old==null else old.tiles
			replacement=entry.tiles
			break
		originals.erase(int(entry.id))
	if replacement.is_empty() and not originals.is_empty(): former=originals.values()[0].tiles
	%Before.bind(former,catalog)
	%After.bind(replacement,catalog)
	%Before.visible=not former.is_empty()
	%After.visible=not replacement.is_empty()
	%Delta.text="→" if not former.is_empty() and not replacement.is_empty() else ("−" if replacement.is_empty() else "+")
	if replacement.is_empty(): %Change.move_child(%Delta,0)
