#let tbl(headers, rows) = {
  block(width: 100%, breakable: false, align(center, table(
    columns: headers.len(),
    align: center,
    stroke: 0.4pt + luma(190),
    fill: (x, y) => if y == 0 { rgb("#e8eef6") } else { none },
    inset: (x: 5pt, y: 3pt),
    ..headers.map(h => strong(text(h))),
    ..rows.flatten().map(v => text(v)),
  )))
}

#let bdd-picture(nodes, edges, width: 10cm, height: 5.6cm) = align(center, box(width: width, height: height)[
  #for edge in edges {
    let a = nodes.find(n => n.at(0) == edge.at(0))
    let b = nodes.find(n => n.at(0) == edge.at(1))
    let line-stroke = if edge.at(2) == 0 {
      (paint: rgb("#60748f"), thickness: 0.8pt, dash: "dashed")
    } else {
      0.9pt + rgb("#243b61")
    }
    place(top + left, line(
      start: (a.at(2) * 1cm, a.at(3) * 1cm),
      end: (b.at(2) * 1cm, b.at(3) * 1cm),
      stroke: line-stroke,
    ))
  }
  #for node in nodes {
    place(top + left, dx: node.at(2) * 1cm - 0.5cm, dy: node.at(3) * 1cm - 0.22cm,
      box(width: 1cm, height: 0.44cm, fill: rgb("#eef2f8"), stroke: 0.6pt + rgb("#243b61"), radius: 2pt,
        align(center + horizon, text(size: 9pt, node.at(1)))))
  }
])
