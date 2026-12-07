extends RefCounted
## The slot identifies one voyage and preserves its opaque Rust checkpoint.

const PATH := "user://journey.save"

static func exists() -> bool:
	return FileAccess.file_exists(PATH)

static func slot() -> Dictionary:
	var file := FileAccess.open(PATH, FileAccess.READ)
	if not file: return {}
	var data: Variant = JSON.parse_string(file.get_as_text())
	if not data is Dictionary or not data.get("checkpoint") is String or not data.get("voyage") is String: return {}
	return data

static func read() -> String:
	return slot().get("checkpoint", "")

static func write(payload: String, token: String = "") -> Error:
	if payload.is_empty(): return ERR_INVALID_DATA
	if token.is_empty(): token = slot().get("voyage", "")
	if token.is_empty(): token = Crypto.new().generate_random_bytes(16).hex_encode()
	return replace_file(PATH, JSON.stringify({"voyage":token, "checkpoint":payload}))

static func replace_file(path: String, text: String) -> Error:
	var absolute := ProjectSettings.globalize_path(path)
	var temp := absolute + ".%d.tmp" % OS.get_process_id()
	var file := FileAccess.open(temp, FileAccess.WRITE)
	if not file: return FileAccess.get_open_error()
	file.store_string(text)
	file.flush()
	var error := file.get_error()
	file.close()
	if error == OK: error = DirAccess.rename_absolute(temp, absolute)
	if error != OK: DirAccess.remove_absolute(temp)
	return error

static func clear() -> Error:
	return DirAccess.remove_absolute(ProjectSettings.globalize_path(PATH)) if exists() else OK
