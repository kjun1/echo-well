extends RefCounted
## Presentation IDs only: rules, charge ownership and granted damage come from the server.

const RIPPER := preload("res://assets/relics/seam_ripper.svg")
const SPINDLE := preload("res://assets/relics/dew_spindle.svg")

static func emblem(id: String) -> Texture2D:
	match id:
		"seam_ripper", "crosscut": return RIPPER
		"dew_spindle", "rainstitch": return SPINDLE
		_: return null

static func is_core(id: String) -> bool:
	return id in ["seam_ripper","dew_spindle"]
