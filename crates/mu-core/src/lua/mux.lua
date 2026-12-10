-- The parser of the TinyMUX forms of page, whisper, pose and emit.
-- Each pattern is anchored at the start of the line, or runs once over the line, so the steps
-- of a call grow linearly with the length of the line.

local mux = {}

local function is_space(byte)
	return byte == 32 or (byte >= 9 and byte <= 13)
end

-- `text` without its leading and trailing spaces. A pattern `%s+$` tries each run of spaces from
-- each of its starts, so the end is found with a loop from the last byte.
local function trim(text)
	local first = string.find(text, "%S")
	if first == nil then
		return ""
	end
	local last = #text
	while is_space(string.byte(text, last)) do
		last -= 1
	end
	return string.sub(text, first, last)
end

-- The names of a list: split at each comma if the list holds one, else at each run of spaces.
local function names_of(list)
	local names = {}
	local pattern = if string.find(list, ",", 1, true) then "[^,]+" else "%S+"
	for name in string.gmatch(list, pattern) do
		name = trim(name)
		if name ~= "" then
			table.insert(names, name)
		end
	end
	return names
end

-- The command word, the names, the mark and the text of `line`, if its command word is one of
-- `words` in any case.
local function directed(line, words)
	local word, rest = string.match(line, "^(%a+)%s+(.*)$")
	if word == nil or not words[string.lower(word)] then
		return nil
	end
	local equals = string.find(rest, "=", 1, true)
	if equals == nil then
		return nil
	end
	local names = names_of(string.sub(rest, 1, equals - 1))
	if #names == 0 then
		return nil
	end
	local text = string.gsub(string.sub(rest, equals + 1), "^%s+", "")
	local mark = string.match(text, "^[:;]")
	if mark then
		text = string.sub(text, 2)
	end
	return { command = word, names = names, mark = mark, text = text }
end

function mux.page(line)
	return directed(line, { p = true, page = true })
end

function mux.whisper(line)
	return directed(line, { w = true, whisper = true })
end

function mux.pose(line)
	local mark, text = string.match(line, "^([:;])(.*)$")
	if mark == nil then
		return nil
	end
	return { mark = mark, text = text }
end

function mux.emit(line)
	local after = string.match(line, "^\\\\?(.*)$")
	if after then
		return { form = "\\", text = (string.gsub(after, "^ ", "")) }
	end
	local word, text = string.match(line, "^(@?%a+)%s+(.*)$")
	if word == nil then
		return nil
	end
	word = string.lower(word)
	if word ~= "emit" and word ~= "@emit" then
		return nil
	end
	return { form = word, text = text }
end

-- The names joined by `separator`. If `quote` is true, a name with a space is in double quotes.
function mux.join(names, separator, quote)
	local parts = {}
	for _, name in ipairs(names) do
		if quote and string.find(name, " ", 1, true) then
			name = '"' .. name .. '"'
		end
		table.insert(parts, name)
	end
	return table.concat(parts, separator)
end

return mux
