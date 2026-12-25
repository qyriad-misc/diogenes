-- Dumps what the Accessibility API shows for one app: every window with its
-- whole contents, and the menu bar three levels deep. Read through System
-- Events, which the hosted runners allow osascript to drive.
--
-- usage: osascript axdump.applescript <bundle identifier>

on run argv
	set bundleID to item 1 of argv
	set out to ""
	tell application "System Events"
		set procs to (every process whose bundle identifier is bundleID)
		if (count of procs) is 0 then return "no process with bundle identifier " & bundleID
		set proc to item 1 of procs
		set out to out & "process \"" & (name of proc as text) & "\" frontmost=" & (frontmost of proc as text) & linefeed
		tell proc
			set out to out & "windows: " & (count of windows) & linefeed
			repeat with w in windows
				set out to out & my describe(w, 0)
				try
					set out to out & "  AXDocument=" & (value of attribute "AXDocument" of w as text) & linefeed
				end try
				try
					-- Bound first: iterating the property itself asks for the
					-- whole tree again on every step.
					set elementList to entire contents of w
					repeat with e in elementList
						set out to out & my describe(contents of e, 1)
					end repeat
				on error message
					set out to out & "  (entire contents failed: " & message & ")" & linefeed
				end try
			end repeat
			set out to out & "menu bar:" & linefeed
			try
				repeat with barItem in menu bar items of menu bar 1
					set out to out & "  [" & (name of barItem as text) & "]" & linefeed
					try
						repeat with menuItem in menu items of menu 1 of barItem
							set out to out & my describeMenuItem(menuItem, 2)
							try
								repeat with subItem in menu items of menu 1 of menuItem
									set out to out & my describeMenuItem(subItem, 3)
								end repeat
							end try
						end repeat
					end try
				end repeat
			on error message
				set out to out & "  (menu bar failed: " & message & ")" & linefeed
			end try
		end tell
	end tell
	return out
end run

on indent(depth)
	set pad to ""
	repeat depth times
		set pad to pad & "  "
	end repeat
	return pad
end indent

on describeMenuItem(menuItem, depth)
	tell application "System Events"
		set itemName to "--------"
		try
			set itemName to "\"" & (name of menuItem as text) & "\""
		end try
		set itemEnabled to "?"
		try
			set itemEnabled to (enabled of menuItem as text)
		end try
		return my indent(depth) & itemName & " enabled=" & itemEnabled & linefeed
	end tell
end describeMenuItem

on describe(e, depth)
	tell application "System Events"
		set line_ to my indent(depth)
		try
			set line_ to line_ & (class of e as text)
		end try
		try
			set line_ to line_ & " role=" & (role of e as text)
		end try
		try
			set line_ to line_ & " subrole=" & (subrole of e as text)
		end try
		try
			set line_ to line_ & " name=\"" & (name of e as text) & "\""
		end try
		try
			set line_ to line_ & " desc=\"" & (description of e as text) & "\""
		end try
		try
			set line_ to line_ & " value=\"" & (value of e as text) & "\""
		end try
		try
			set line_ to line_ & " enabled=" & (enabled of e as text)
		end try
		try
			set line_ to line_ & " position=" & (item 1 of (position of e) as text) & "," & (item 2 of (position of e) as text)
		end try
		return line_ & linefeed
	end tell
end describe
