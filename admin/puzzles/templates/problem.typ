#set page(
  width: 600pt,
  height: auto,
  margin: 24pt,
)

#set text(size: 24pt)

#let heading = sys.inputs.at("heading", default: "")
#let content = sys.inputs.at("content")

#if heading != "" [
  #text(size: 32pt, weight: "bold")[#heading]
  #v(24pt)
]

#eval(content, mode: "markup")
