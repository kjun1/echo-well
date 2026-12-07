extends Control
## Screen router. UI selections are proposals; only an accepted server command changes the run.

signal action(id:String,value:String)
signal levels_changed(muted:bool,music_db:float,effects_db:float)
var page:=""
var panels:Dictionary={}
var next_action:=""
var next_value:=""
@onready var confirm:ConfirmationDialog=$ReplaceSave

func _ready()->void:
	panels={"title":%Title,"selection":%Loadouts,"map":%Map,"visit":%Visit,"inspect":%Inspect,"pause":%Pause,"results":%Results,"settings":%Settings}
	for id in panels:
		if id!="settings":panels[id].action.connect(action.emit)
	%Settings.levels_changed.connect(levels_changed.emit)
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

func present(id:String,s:Dictionary,online:bool,saved:bool,last:String,mixer:Array)->void:
	page=id
	visible=id!="battle"
	for key in panels:panels[key].visible=key==id
	if not visible:return
	var caption:Dictionary={"title":"", "selection":"CREW", "map":"NAVIGATION", "visit":"WAYPOINT", "inspect":"INVENTORY", "pause":"PAUSED", "settings":"AUDIO", "results":"VOYAGE RECORD"}
	%Section.text=caption.get(id,"")
	%ViewBuild.visible=id in ["map","visit"]
	%Menu.visible=id not in ["title","settings","pause","results"]
	%Menu.text="Menu  ·  Esc" if id in ["map","visit"] else "Back  ·  Esc"
	match id:
		"title":
			%Title.bind(online,saved)
			%Title.get_node("%LastVoyage").text=last
		"settings":%Settings.setup(mixer[0],mixer[1],mixer[2])
		"selection":%Loadouts.bind(s)
		"map":%Map.bind(s)
		"visit":%Visit.bind(s)
		"inspect":%Inspect.bind(s)
		"pause":%Pause.bind(s)
		"results":%Results.bind(s)

func notice(message:String, reconnect:bool)->void:
	%Notice.visible=not message.is_empty()
	%NoticeText.text=message
	%Reconnect.visible=reconnect

func shortcut(event:InputEvent)->bool:
	if confirm.visible or not event is InputEventKey or not event.pressed or event.echo:return false
	var key:int=event.keycode
	if page=="selection" and key>=KEY_1 and key<=KEY_9:
		%Loadouts.select(key-KEY_1)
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
