extends RefCounted
## Native display, keyboard and mixer preferences, independent of voyage/profile data.

const PATH := "user://preferences.cfg"
const Disk = preload("res://journey/checkpoint.gd")
const SIZES := [Vector2i(960,540), Vector2i(1280,720), Vector2i(1600,900), Vector2i(1920,1080)]
const BINDINGS := {"move_left":"Move left", "move_right":"Move right", "flip":"Turn piece", "soft_drop":"Lower piece", "hard_drop":"Lock piece"}
const FIXED_KEYS := [KEY_ESCAPE,KEY_TAB,KEY_ENTER,KEY_KP_ENTER,KEY_B,KEY_P,KEY_M,KEY_1,KEY_2,KEY_3,KEY_4,KEY_SHIFT,KEY_CTRL,KEY_ALT,KEY_META]
var config := ConfigFile.new()
var read_error := OK
var muted := false
var master := 0.0
var music := 0.0
var effects := 0.0
var resolution := 1
var fullscreen := false

func _init() -> void:
	if FileAccess.file_exists(PATH): read_error = config.load(PATH)
	muted = bool(config.get_value("audio","muted",false))
	master = _gain("master_db")
	music = _gain("music_db")
	effects = _gain("effects_db")
	resolution = clampi(int(config.get_value("window","size",1)),0,SIZES.size()-1)
	fullscreen = bool(config.get_value("window","fullscreen",false))
	for action in BINDINGS:
		if config.has_section_key("keys",action):
			_replace_keys(action,int(config.get_value("keys",action)))

func _gain(key: String) -> float:
	return clampf(float(config.get_value("audio",key,0.0)),-40.0,0.0)

func save() -> Error:
	config.set_value("audio","muted",muted)
	config.set_value("audio","master_db",master)
	config.set_value("audio","music_db",music)
	config.set_value("audio","effects_db",effects)
	config.set_value("window","size",resolution)
	config.set_value("window","fullscreen",fullscreen)
	return Disk.replace_file(PATH,config.encode_to_text())

func apply_window(window: Window) -> void:
	window.mode = Window.MODE_FULLSCREEN if fullscreen else Window.MODE_WINDOWED
	if not fullscreen:
		window.size = SIZES[resolution]
		window.move_to_center()

func apply_audio(audio: Node, panel: Control) -> void:
	panel.muted = muted
	AudioServer.set_bus_volume_db(0,master)
	AudioServer.set_bus_mute(0,master <= -40)
	audio.set_levels(music,effects)

static func key_label(action: String) -> String:
	var names := PackedStringArray()
	for e in InputMap.action_get_events(action):
		if e is InputEventKey: names.append(OS.get_keycode_string(e.keycode))
	return " / ".join(names)

static func _replace_keys(action: String, code: Key) -> void:
	for old in InputMap.action_get_events(action):
		if old is InputEventKey: InputMap.action_erase_event(action,old)
	var replacement := InputEventKey.new()
	replacement.keycode = code
	InputMap.action_add_event(action,replacement)

func rebind(action: String, key: InputEventKey) -> String:
	if key.keycode in FIXED_KEYS or key.alt_pressed or key.ctrl_pressed or key.meta_pressed or key.shift_pressed:
		return tr("Choose a single key that is not a menu shortcut.")
	for other in BINDINGS:
		if other != action and key.is_action(other):
			return tr("That key already controls %s.") % tr(BINDINGS[other])
	_replace_keys(action,key.keycode)
	config.set_value("keys",action,key.keycode)
	return ""

func reset_keys() -> void:
	if config.has_section("keys"): config.erase_section("keys")
	InputMap.load_from_project_settings()
