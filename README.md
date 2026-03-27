# yaml-star
A yaml to C++ header converter to simplify configuration files on slower hardware
# The why
Simply put, I needed a way to embed config files into embedded c++ programs without the overhead of a yaml parser. This is also useful for systems that do not have filesystems.
# How to use
In your build process/terminal, type
```bash
yamlstar <input yaml file>
```
If you want to specify the output file, you can do so with the `--output` flag:
```bash
yamlstar <input yaml file> --output test.hpp
```