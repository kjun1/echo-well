extends Button

func bind(slot: int, offer: Dictionary, deck: Array, catalog: Dictionary) -> void:
	%Index.text="[%d]   %s" % [slot+1,str(offer.get("icon","edit")).to_upper()]
	%Name.text=offer.name
	%Description.text=offer.description
	%Count.text=tr("%d → %d entries") % [deck.size(),offer.deck_after.size()]
	var originals: Dictionary={}
	for entry in deck:
		originals[int(entry.id)]=entry
	var former: Array=[]
	var replacement: Array=[]
	for entry in offer.deck_after:
		var old: Variant=originals.get(int(entry.id))
		if old==null or entry.tiles!=old.tiles:
			former=[] if old==null else old.tiles
			replacement=entry.tiles
			break
		originals.erase(int(entry.id))
	if replacement.is_empty() and not originals.is_empty():
		former=originals.values()[0].tiles
	%Before.bind(former,catalog)
	%After.bind(replacement,catalog)
