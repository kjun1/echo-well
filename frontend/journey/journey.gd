extends Control
## Screen router. UI selections are proposals; only an accepted server command changes the run.

signal action(id:String,value:String)
signal preferences_changed(section:String)
var page:=""
var panels:Dictionary={}
var next_action:=""
var next_value:=""
@onready var confirm:ConfirmationDialog=$ReplaceSave

func _ready()->void:
	panels={"title":%Title,"selection":%Loadouts,"map":%Map,"visit":%Visit,"inspect":%Inspect,"pause":%Pause,"results":%Results,"settings":%Settings,"records":%Records}
	for id in panels:
		if id!="settings":panels[id].action.connect(action.emit)
	%Settings.updated.connect(preferences_changed.emit)
	%Settings.back_requested.connect(action.emit.bind("back",""))
	%ViewBuild.pressed.connect(action.emit.bind("inspect",""))
	%Menu.pressed.connect(func():action.emit("pause" if page in ["map","visit"] else "back",""))
	%Reconnect.pressed.connect(action.emit.bind("reconnect",""))
	confirm.confirmed.connect(func(): action.emit(next_action,next_value))

func ask(command:String,value:String,question:String)->void:
	next_action=command
	next_value=value
	confirm.dialog_text=question
	confirm.popup_centered(Vector2i(430,155))

func present(id:String,s:Dictionary,online:bool,saved:bool,profile:RefCounted,prefs:RefCounted)->void:
	page=id
	visible=id!="battle"
	for key in panels:panels[key].visible=key==id
	if not visible:return
	var caption:Dictionary={"title":"", "selection":"CREW", "map":"NAVIGATION", "visit":"WAYPOINT", "inspect":"INVENTORY", "pause":"PAUSED", "records":"PROFILE", "settings":"PREFERENCES", "results":"VOYAGE RECORD"}
	%Section.text=caption.get(id,"")
	%ViewBuild.visible=id in ["map","visit"]
	%Menu.visible=id not in ["title","settings","records","pause","results"]
	%Menu.text="Menu  ·  Esc" if id in ["map","visit"] else "Back  ·  Esc"
	match id:
		"title":
			%Title.bind(online,saved)
			%Title.get_node("%LastVoyage").text=profile.last_result()
		"settings":%Settings.setup(prefs)
		"records":%Records.bind(profile,saved,s)
		"selection":%Loadouts.bind(s,profile)
		"map":%Map.bind(s)
		"visit":%Visit.bind(s)
		"inspect":
			%Inspect.bind(s)
			%Inspect.get_node("%Back").grab_focus.call_deferred()
		"pause":%Pause.bind(s)
		"results":%Results.bind(s)

func notice(message:String, reconnect:bool)->void:
	%Notice.visible=not message.is_empty()
	%NoticeText.text=message
	%Reconnect.visible=reconnect

func shortcut(event:InputEvent)->bool:
	if confirm.visible:return false
	if event is InputEventJoypadButton and event.pressed:
		return _pad_shortcut(event)
	if not event is InputEventKey or not event.pressed or event.echo:return false
	var key:int=event.keycode
	# Let Enter activate the focused native button, dropdown or slider.
	if key in [KEY_ENTER,KEY_KP_ENTER] and get_viewport().gui_get_focus_owner()!=null and page!="map":return false
	if page=="selection" and key>=KEY_1 and key<=KEY_9:
		%Loadouts.select(key-KEY_1)
		if not %Loadouts.get_node("%Depart").disabled:%Loadouts.get_node("%Depart").grab_focus()
	elif page=="map" and key>=KEY_1 and key<=KEY_9:
		%Map.select_by_number(key-KEY_1)
	elif page=="visit" and key>=KEY_1 and key<=KEY_9:
		%Visit.select_by_number(key-KEY_1)
	elif page=="selection" and key in [KEY_ENTER,KEY_KP_ENTER]:
		%Loadouts.depart()
	elif page=="map" and key in [KEY_ENTER,KEY_KP_ENTER]:
		%Map.travel()
	elif page=="title" and key in [KEY_N,KEY_C,KEY_O,KEY_Q]:action.emit({KEY_N:"new_journey",KEY_C:"continue",KEY_O:"settings",KEY_Q:"quit"}[key],"")
	elif page=="pause" and key in [KEY_S,KEY_O,KEY_B,KEY_ENTER,KEY_KP_ENTER]:action.emit({KEY_S:"save_title",KEY_O:"settings",KEY_B:"inspect",KEY_ENTER:"back",KEY_KP_ENTER:"back"}[key],"")
	elif page=="results" and key in [KEY_ENTER,KEY_KP_ENTER]:action.emit("retry","")
	elif page in ["map","visit"] and key==KEY_B:action.emit("inspect","")
	elif key in [KEY_ESCAPE,KEY_P] and page!="title":action.emit("pause" if page in ["map","visit"] else "back","")
	else:return false
	return true

func _pad_shortcut(event:InputEventJoypadButton)->bool:
	if event.button_index in [JOY_BUTTON_B,JOY_BUTTON_START] and page!="title":
		action.emit("pause" if page in ["map","visit"] else "back","")
	elif page=="map" and event.button_index in [JOY_BUTTON_DPAD_LEFT,JOY_BUTTON_DPAD_RIGHT,JOY_BUTTON_DPAD_UP,JOY_BUTTON_DPAD_DOWN]:
		if not %Map.open.is_empty():
			var step:=1 if event.button_index in [JOY_BUTTON_DPAD_RIGHT,JOY_BUTTON_DPAD_DOWN] else -1
			%Map.select_by_number(posmod(%Map.open.find(%Map.selection)+step,%Map.open.size()))
	elif page=="map" and event.button_index==JOY_BUTTON_A: %Map.travel()
	elif page=="map" and event.button_index==JOY_BUTTON_Y: action.emit("inspect","")
	else: return false
	return true
