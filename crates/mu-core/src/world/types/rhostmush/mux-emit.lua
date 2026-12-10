-- RhostMUSH: the emit with a backslash is `\\`, and `emit` becomes `@emit`.
local mux = require("@mu/mux")

mu.on_input(function(line)
	local emit = mux.emit(line)
	if emit == nil then
		return nil
	end
	if emit.form == "\\" then
		return "\\\\" .. emit.text
	end
	if emit.form == "emit" then
		return "@emit " .. emit.text
	end
end)
