extends RefCounted
## Keep the confirmed checkpoint and subsequent acknowledged inputs for reconnection.

const DISK = preload("res://journey/checkpoint.gd")
var checkpoint := ""
var tail: Array[Dictionary] = []
var origin: Dictionary = {}
var token := ""

func begin(s: Dictionary, seed_value: int, saved_token: String = "") -> void:
	checkpoint = ""
	tail.clear()
	origin = {"op":"new", "seed":seed_value, "loadout":s.loadout_id, "run":s.run_id}
	token = saved_token if not saved_token.is_empty() else Crypto.new().generate_random_bytes(16).hex_encode()

func accept_checkpoint(payload: String) -> Error:
	if payload.is_empty(): return ERR_INVALID_DATA
	checkpoint = payload
	tail.clear()
	return DISK.write(payload, token)

func restore_command() -> Dictionary:
	return {"op":"load", "checkpoint":checkpoint} if not checkpoint.is_empty() else origin
