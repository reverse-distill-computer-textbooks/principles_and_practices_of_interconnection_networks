# Principles and Practices of Interconnection Networks: study guide

Original college-level study notes for **William J. Dally and Brian Towles, Morgan Kaufmann, 2004, first edition** (ISBN 9780122007514). Start with the [reading path and labs](start.md) or the [chapter index](CHAPTERS.md).

The [publisher edition record](https://shop.elsevier.com/books/principles-and-practices-of-interconnection-networks/dally/978-0-12-200751-4) and [printed contents scan](https://external.dandelon.com/download/attachments/dandelon/ids/DE004041DD113022A4CB5C1257DD4003ABA30.pdf) anchor 25 chapters, three appendices, and 286 numbered entries, 116 nested. Titles are paraphrased and section IDs follow the print edition. These notes, practice questions, diagram and implementations are original.

## Read locally

From the repository root run `python3 -m http.server 8000` and open [http://localhost:8000](http://localhost:8000). The browser reader uses pinned CDN libraries for Markdown and code rendering. The Markdown also works directly on GitHub. Intended [GitHub Pages URL](https://reverse-distill-computer-textbooks.github.io/principles_and_practices_of_interconnection_networks/) (not deployed from this private repo).

## Run the labs

The Python 3.10+ and Rust 2021 labs use only standard libraries, and do not send packets or access networks. The RTL lab uses Icarus Verilog or an equivalent SystemVerilog simulator.

```sh
python3 -m unittest discover -s tests -v
for lab in channel_dependencies switch_matching; do
  python3 "examples/python/$lab.py"
  rustc --edition=2021 --test "examples/rust/$lab.rs" -o "/tmp/$lab-test"
  "/tmp/$lab-test"
  rustc --edition=2021 "examples/rust/$lab.rs" -o "/tmp/$lab-demo"
  "/tmp/$lab-demo"
done
iverilog -g2012 -s rr4_tb -o /tmp/rr4 examples/systemverilog/rr4.sv examples/systemverilog/rr4_tb.sv
vvp /tmp/rr4
```

Both paired ports test 4,096 four-node digraphs and 512 three-by-three request matrices against independent exhaustive oracles. The RTL simulation checks 128 combinations (all starting priorities, request masks, and acceptance values), plus 12 accepted rounds with a stall before each one. These tests cover the stated models; they do not establish system-wide throughput, timing closure, or deadlock freedom for an unspecified network.

The [MIT license](LICENSE) covers original material, not the textbook or third-party packages. This companion is not affiliated with the authors or publisher.
