-- Evennia: a pose with no space is `:` before `'`, `,` or `:`.
local mux = require("@mu/mux")

local joined = { ["'"] = true, [","] = true, [":"] = true }

mu.on_input(function(line)
	local pose = mux.pose(line)
	if pose and pose.mark == ";" and joined[string.sub(pose.text, 1, 1)] then
		return ":" .. pose.text
	end
end)
