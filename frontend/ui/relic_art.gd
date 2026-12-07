extends RefCounted
## Named visual families. Unassigned gear still gets a visible, neutral emblem.

const EMBLEMS := {
	"edge": preload("res://assets/relics/seam_ripper.svg"),
	"dew": preload("res://assets/relics/dew_spindle.svg")
}
const FALLBACK := preload("res://assets/pleatwake.svg")

static func emblem(style: String) -> Texture2D:
	return EMBLEMS.get(style, FALLBACK)

static func source(relics: Array, id: String) -> Dictionary:
	for relic in relics:
		if relic.id == id: return relic
	return {}

static func pose(style: String, charging: bool) -> String:
	if style == "dew": return "heal" if charging else "parry"
	return "bank" if charging else "technique"

static func cue(style: String, charging: bool) -> String:
	if style in ["edge", "dew"]: return style + ("_bank" if charging else "_spend")
	return "bank" if charging else "technique"
