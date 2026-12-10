-- TinyMUX: `emit` becomes `@emit`.
local mux = require("@mu/mux")

mu.on_input(function(line)
	local emit = mux.emit(line)
	if emit and emit.form == "emit" then
		return "@emit " .. emit.text
	end
end)
