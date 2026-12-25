#set page(
  width: 600pt,
  height: auto,
  margin: 12pt,
)

#set text(size: 12pt)

#let heading = sys.inputs.at("heading", default: "")
#let content = sys.inputs.at("content")

#if heading != "" [
  #text(size: 16pt, weight: "bold")[#heading]
  #v(12pt)
]

#eval(content, mode: "markup")
