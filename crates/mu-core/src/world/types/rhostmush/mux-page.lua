-- RhostMUSH: a page with a comma in its list names its receivers with commas and no space.
local mux = require("@mu/mux")

mu.on_input(function(line)
	local page = mux.page(line)
	if page == nil then
		return nil
	end
	local comma = string.find(line, ",", 1, true)
	if comma and comma < string.find(line, "=", 1, true) then
		return page.command .. " " .. mux.join(page.names, ",", false) .. "=" .. (page.mark or "") .. page.text
	end
end)
