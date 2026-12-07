extends Control
signal action(id:String,value:String)
func _ready() -> void:
	for pair in [[%New,"new_journey"],[%Continue,"continue"],[%Records,"records"],[%Settings,"settings"],[%Quit,"quit"]]:
		pair[0].pressed.connect(action.emit.bind(pair[1],""))
func bind(online:bool, saved:bool) -> void:
	%New.disabled=not online
	%Continue.disabled=not (online and saved)
	(%Continue if saved and online else %New).grab_focus.call_deferred()
