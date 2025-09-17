# massspec-rs
`massspec-rs` 是一套用 Rust 语言写的，用来处理质谱数据的命令行工具。

> [!NOTE]
> 本项目使用了 Rust 的不安全功能来简化二进制文件处理等操作。作者已尽可能在用到这些功能的地方解释了为什么这些功能可以在这里用，但未必能做到详尽。还请见谅。

## 工具
### catlabel
catlabel（“合并标注”） 能将多个 pLabel 文件合并成一个文件，并同时将相关的谱图也一起合并。

基本用法：

```console
$ catlabel 甲.plabel 乙.plabel -m 合并谱图.mgf > 合并.plabel
```

参数：

  - **-m**, **--mgf** 文件 &mdash; 指定输出谱图的文件名。默认不输出合并的谱图。
  - **-h** &mdash; 显示帮助
  - **-V** &mdash; 显示 catlabel 的版本

## 许可
本工具集按照 MIT 许可证开源，授权内容如下。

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
