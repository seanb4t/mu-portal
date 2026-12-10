-- Evennia: `whisper`, the names with commas, ` = ` and the text. It has no pose in a whisper.
local mux = require("@mu/mux")

mu.on_input(function(line)
	local whisper = mux.whisper(line)
	if whisper == nil then
		return nil
	end
	if whisper.mark then
		return mu.refuse("Evennia has no pose in a whisper.")
	end
	return "whisper " .. mux.join(whisper.names, ",", false) .. " = " .. whisper.text
end)
