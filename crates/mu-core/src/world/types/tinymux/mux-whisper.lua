-- TinyMUX: a whisper with a comma in its list names its receivers with spaces, and a name with a
-- space in double quotes. The game reads each other whisper as typed, also one with a double quote.
local mux = require("@mu/mux")

mu.on_input(function(line)
	local whisper = mux.whisper(line)
	if whisper == nil then
		return nil
	end
	local list = string.match(line, "^[^=]*")
	if string.find(list, ",", 1, true) and not string.find(list, '"', 1, true) then
		return whisper.command .. " " .. mux.join(whisper.names, " ", true) .. "=" .. (whisper.mark or "") .. whisper.text
	end
end)
