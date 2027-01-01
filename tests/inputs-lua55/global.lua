global x = 1
global y, z = 2, 3
global x <const> = 1
global y <const>, z = 2, 3
global <const> a, b
global print, _G
global *
global <const> *
global   spaced ,   names   =   1 ,   2
global  *
global   <const>   *
global aVeryLongGlobalNameNumberOne, aVeryLongGlobalNameNumberTwo, aVeryLongGlobalNameNumberThree = someFunctionCall(argumentOne), anotherFunctionCall(argumentTwo), 3
local aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa = someFunction(1234567)
global aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa = someFunction(1234567)
global t = {
	-- comment
	1,
}
global f = function()
	return 1
end

-- comment before
global b = 1 -- trailing comment
global c -- comment
global * -- comment
global --[[ between ]] d = 1
global <const> --[[ after attribute ]] e
global <const> -- line comment after attribute
*
global g = 1;
global h = f;
(print)("semicolon required")

do
	global nested = 1
	global *
end
