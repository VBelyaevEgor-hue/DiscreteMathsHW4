#set page(paper: "a4", margin: (left: 2cm, right: 2cm, top: 2cm, bottom: 2.3cm), numbering: "1")
#set text(font: ("PT Serif", "Libertinus Serif", "Times New Roman"), size: 11pt, lang: "ru")
#set par(justify: true, leading: 0.62em)
#show heading.where(level: 1): it => block(spacing: 1.4em, below: 0.8em)[
  #text(size: 14pt, weight: "bold", fill: rgb("#1a2b49"), it.body)
]
#show heading.where(level: 2): it => block(spacing: 1.1em, below: 0.6em)[
  #text(size: 12pt, weight: "bold", fill: rgb("#243b61"), it.body)
]
#show heading.where(level: 3): it => block(spacing: 0.9em, below: 0.5em)[
  #text(size: 11pt, weight: "bold", fill: rgb("#2d4a77"), it.body)
]
#align(center)[
  #text(size: 16pt, weight: "bold")[Дискретная математика: Домашнее задание №4] \
  #v(2mm)
  #text(size: 13pt)[Тема: Логика, схемы и коды]
]
#v(1mm)
#line(length: 100%, stroke: 0.6pt + luma(120))
#v(4mm)

#block(inset: 8pt, fill: rgb("#eef2f8"), radius: 3pt)[
  Пояснение к №5 находится в #raw("tasks/task05.typ"), файл Rust — #raw("task05.rs"). Для №6 проверка резолюций находится в #raw("task06.rs"), для №7 построение КНФ и SAT-проверка находятся в #raw("task07.rs").
  #linebreak()
  #link("https://github.com/VBelyaevEgor-hue/DiscreteMathsHW4")[#raw("https://github.com/VBelyaevEgor-hue/DiscreteMathsHW4")]
]

#include "tasks/task01.typ"
#include "tasks/task02.typ"
#include "tasks/task03.typ"
#include "tasks/task04.typ"
#include "tasks/task05.typ"
#include "tasks/task06.typ"
#include "tasks/task07.typ"
#include "tasks/task08.typ"
#include "tasks/task09.typ"
#include "tasks/task10.typ"

