local <const> x, y = 1, 2
local <const> a
local <close> handle = io.open("file")
local  <const>   spaced ,  names = 1 , 2
local <const> mixed, other <close> = 1, 2
local <const> aVeryLongVariableNameNumberOne, aVeryLongVariableNameNumberTwo, aVeryLongVariableNameNumberThree = someFunctionCall(argumentOne), anotherFunctionCall(argumentTwo), 3
local <const> aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa = someFunction(1234567)

-- comment before
local <const> b = 1 -- trailing comment
local <const> c -- trailing comment without a value
local --[[ before ]] <const> --[[ after ]] d = 1

do
	local <const> nested = function()
		return 1
	end
end

local <const> -- line comment before names
a = 1
local <const -- line comment inside attribute
> b = 2
do
	local <const> -- line comment in nested block
	c = 3
end
local < -- line comment after opening bracket
const> d = 4
do
	local < -- line comment nested opening
	const> e = 5
end
