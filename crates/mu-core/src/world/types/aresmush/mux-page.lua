-- AresMUSH: a page names its receivers with spaces. A name is one word, so a name with a space
-- is refused.
local mux = require("@mu/mux")

mu.on_input(function(line)
	local page = mux.page(line)
	if page then
		for _, name in page.names do
			if string.find(name, " ", 1, true) then
				return mu.refuse("AresMUSH has no name with a space.")
			end
		end
		return page.command .. " " .. mux.join(page.names, " ", false) .. "=" .. (page.mark or "") .. page.text
	end
end)
