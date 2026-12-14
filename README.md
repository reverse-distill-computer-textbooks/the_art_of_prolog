# The Art of Prolog (1986): study guide

Original notes for Leon Sterling and Ehud Shapiro, *The Art of Prolog: Advanced Programming Techniques*, MIT Press, first edition, 1986, ISBN 0-262-19250-0. The [publisher’s scan](https://mitp-content-server.mit.edu/books/content/sectbyfn/books_pres_0/1407/1407.pdf?dl=1) verifies the contents; it is a later printing of the first edition. See the [chapter index](CHAPTERS.md).

Run `python3 -m http.server 8000` in this directory and visit http://localhost:8000 for the searchable reader. The renderer loads highlighting and Markdown libraries from CDNs. The repository is private and has no public Pages deployment.

## Test the two labs

```sh
for lab in closure difference; do
  python3 examples/python/$lab.py
  python3 examples/python/$lab.py --test
  rustc --edition 2021 examples/rust/$lab.rs -o /tmp/art-prolog-$lab
  /tmp/art-prolog-$lab
  rustc --edition 2021 --test examples/rust/$lab.rs -o /tmp/art-prolog-$lab-test
  /tmp/art-prolog-$lab-test
done
```

The [license](LICENSE) applies to this guide's original notes, examples, and diagram, not the textbook.
