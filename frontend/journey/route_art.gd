extends RefCounted

const ICONS := {
	"battle":preload("res://assets/route/battle.svg"), "boss":preload("res://assets/route/boss.svg"),
	"shop":preload("res://assets/route/shop.svg"), "rest":preload("res://assets/route/rest.svg"),
	"event":preload("res://assets/route/event.svg"), "elite":preload("res://assets/route/elite.svg")
}

static func location(s:Dictionary) -> Dictionary:
	for stop in s.get("map_nodes",[]):
		if stop.id==s.get("node_id"): return stop
	return {}
