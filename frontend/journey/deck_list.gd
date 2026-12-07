extends Control
## Inspect the same tile IDs, pairs and shapes the runtime uses to draw from the bag.

const CHIPS=preload("res://ui/chips.gd")

func bind(entries:Array, tiles:Array) -> void:
	for child in %Entries.get_children():
		%Entries.remove_child(child)
		child.queue_free()
	var defs:Dictionary={}
	for tile in tiles: defs[int(tile.code)]=tile
	for entry in entries:
		var row:=HBoxContainer.new()
		row.mouse_filter=Control.MOUSE_FILTER_IGNORE
		%Entries.add_child(row)
		var id:=Label.new()
		id.theme_type_variation=&"Kicker"
		id.text="%02d" % entry.id
		row.add_child(id)
		var chip=CHIPS.new()
		chip.custom_minimum_size=Vector2(48,23)
		row.add_child(chip)
		chip.bind(entry.tiles,defs)
		var names:=PackedStringArray()
		for code in entry.tiles:
			names.append(str(defs[int(code)].name))
		var pair:=Label.new()
		pair.theme_type_variation=&"Note"
		pair.text=" / ".join(names) + ("  ·  row" if entry.shape == "row" else "")
		if entry.power > 0: pair.text += "  ·  +%d strike on clear" % entry.power
		row.add_child(pair)
