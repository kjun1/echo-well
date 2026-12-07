extends RefCounted
## Store the Rust checkpoint verbatim. A failed write/rename leaves the prior save intact.

const PATH := "user://journey.save"
static func exists()->bool:
	return FileAccess.file_exists(PATH)
static func read()->String:
	var file:=FileAccess.open(PATH,FileAccess.READ)
	return file.get_as_text() if file else ""
static func write(payload:String)->Error:
	if payload.is_empty():return ERR_INVALID_DATA
	var temp:=ProjectSettings.globalize_path(PATH)+".%d.tmp" % OS.get_process_id()
	var file:=FileAccess.open(temp,FileAccess.WRITE)
	if not file:return FileAccess.get_open_error()
	file.store_string(payload)
	file.flush()
	var error:=file.get_error()
	file.close()
	if error==OK:error=DirAccess.rename_absolute(temp,ProjectSettings.globalize_path(PATH))
	if error!=OK:DirAccess.remove_absolute(temp)
	return error
static func clear()->void:
	if exists():DirAccess.remove_absolute(ProjectSettings.globalize_path(PATH))
