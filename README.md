# massspec-rs
**English** | [中文]

[中文]: README-zh

`massspec-rs` is a set of command line tools for handling mass spectrometry
data, written in Rust.

## Components
### catlabel
catlabel merges multiple `.plabel` files into one. The referenced scans
are also extracted and merged into one MGF file.

Basic usage:

```console
$ catlanel a.plabel b.plabel -m merged.mgf > merged.plabel
```

Options:

  - **-m**, **--mgf** \<file\> &mdash; Specify the filename for the MGF
    output. This program produces no MGF files by default.
  - **-h** &mdash; Show help
  - **-V** &mdash; Display version info

## License
Copyright &copy; 2025 Du Yijie.

Permission is hereby granted, free of charge, to any person obtaining
a copy of this software and associated documentation files (the
"Software"), to deal in the Software without restriction, including
without limitation the rights to use, copy, modify, merge, publish,
distribute, sublicense, and/or sell copies of the Software, and to
permit persons to whom the Software is furnished to do so, subject to
the following conditions:

The above copyright notice and this permission notice shall be included
in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.
IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY
CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT,
TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE
SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
