# A VHS tape. See https://github.com/charmbracelet/vhs
Output "target/themes.gif"
Set Theme "Aardvark Blue"
Set FontSize 24
Set Width 1120
Set Height 520
Set Padding 10
Hide
Type "cargo run --quiet --bin themes"
Enter
Sleep 5s
Show
Sleep 500ms
Screenshot "src/content/docs/recipes/render/choose-colors-themes.png"
Sleep 500ms
Hide
Type q
