extends Control
signal action(id:String,value:String)
func _ready() -> void:
	for pair in [[%Resume,"back"],[%Build,"inspect"],[%Settings,"settings"],[%Save,"save_title"],[%Quit,"save_quit"]]:
		pair[0].pressed.connect(action.emit.bind(pair[1],""))
func bind(s:Dictionary) -> void:
	%Info.text="%s   /   %d HP   /   %d coins" % [s.hero_name,s.hp,s.coins]
	%Resume.grab_focus.call_deferred()
