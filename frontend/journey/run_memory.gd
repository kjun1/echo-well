extends RefCounted
## Keep only the last verified checkpoint and inputs acknowledged after it for connection recovery.

const DISK=preload("res://journey/checkpoint.gd")
const HISTORY_FILE:="user://last-voyage.cfg"
var checkpoint:=""
var tail:Array[Dictionary]=[]
var origin:Dictionary={}
var terminal_recorded:=false

func begin(s:Dictionary, seed_value:int)->void:
	checkpoint=""
	tail.clear()
	origin={"op":"new","seed":seed_value,"loadout":s.loadout_id}
	terminal_recorded=false

func accept_checkpoint(payload:String)->Error:
	if payload.is_empty():return ERR_INVALID_DATA
	checkpoint=payload
	tail.clear()
	return DISK.write(payload)

func restore_command()->Dictionary:
	return {"op":"load","checkpoint":checkpoint} if not checkpoint.is_empty() else origin

func record_result(s:Dictionary)->void:
	if terminal_recorded:return
	var record:=ConfigFile.new()
	var wins:int=s.summary.filter(func(f):return f.won).size()
	record.set_value("last","summary",tr("Last voyage: %s  ·  %s  ·  %d fronts passed.") % [s.hero_name,tr("Victory") if s.phase=="won" else tr("Defeat"),wins])
	if record.save(HISTORY_FILE)==OK:terminal_recorded=true
	DISK.clear()

func last_result()->String:
	var record:=ConfigFile.new()
	if record.load(HISTORY_FILE)!=OK:return ""
	return str(record.get_value("last","summary",""))
