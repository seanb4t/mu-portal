-- RhostMUSH: a page with a comma in its list names its receivers with commas and no space, and a
-- name with a space in double quotes. The game reads each other page as typed, also one with a
-- double quote.
local mux = require("@mu/mux")

mu.on_input(function(line)
	local page = mux.page(line)
	if page == nil then
		return nil
	end
	local list = string.match(line, "^[^=]*")
	if string.find(list, ",", 1, true) and not string.find(list, '"', 1, true) then
		return page.command .. " " .. mux.join(page.names, ",", true) .. "=" .. (page.mark or "") .. page.text
	end
end)
