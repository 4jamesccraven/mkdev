![image](./logo/mkdev-logo.svg)
<div align="center">

 ![image](https://img.shields.io/badge/release-3.6.0-orange?color=F1920D)
 ![image](https://img.shields.io/badge/license-GPLv3_or_later-orange?color=F1920D)
 [![image](https://img.shields.io/badge/documentation-🔗-orange?color=F1920D)](https://github.com/4jamesccraven/mkdev/wiki)
 
  **A home for your personal project templates — Capture, Store, Instantiate**

  A passion project written with love, care, and **human** judgement

</div>

Quickstart
----------
### Installation
Install on Linux or macOS with [cargo](https://rust-lang.org/tools/install/):
```sh
cargo install mkdev
```

> [!NOTE]
> Other methods are available, e.g. Nix flakes, the AUR, and binary releases on GitHub.
> ```sh
> yay -S mkdev # AUR
> nix profile install github:4jamesccraven/mkdev # Nix flake
> ```
>
> See [this wiki page](https://github.com/4jamesccraven/mkdev/wiki/Installing) for full details on all the above methods.


### Example Usage
TODO

Features
--------
### Architecturally Simple
Underlying mkdev's project templates are simple TOML files that can be easily parsed and even read if you're brave!
You never even have to see this files if you don't want to, though. mkdev generates, parses, and deploys the recipe data all on its own.

Here's a **real** recipe that I have in my config to generate a bash script[^1]:
```toml
name = "shellscript"             # Unique identifier for the recipe
description = "A shell script"   # Descriptions are optional, user-facing description of what the recipe does

[[contents]]                     # The recipe content data
content = "#!/usr/bin/env bash"
name = "{{name}}"

[[languages]]                    # Language Metadata is auto-generated, and can be ignored via config
colour = [137, 224, 81]
name = "Shell"
```
[^1]: This is slightly cleaned and reorganized because mine is machine-generated, but the data is the same.

### Easy to Template
Use arbitrary shell commands to fill in data in file contents (and paths)! Text surrounded by double curly brackets gets replaced
with whatever you want. This example uses the configs default substitutions (see `man 5 mkdev-config` or [the source]())
```python
'''
{{name}}, my awesome python script!
created: {{day}}/{{month}}/{{year}}
'''
print('Hello, {{user}}')
```
This will render to something like
```python
'''
my-script, my awesome python script!
created: 09/12/26
'''
print('Hello, Alice')
```

### Easy to Organize
Recipes automatically group themselves based on a simple C++/Rust-like namespace syntax:
```sh
mk imprint python::script   # Recipe `script`  belonging to namespace `python`
mk imprint python::library  # Recipe `library` belonging to namespace `python`
mk list --no-description
```
Output:
```
--- python ---   # Namespace
library (Python) # Recipe
script (Python)  # Recipe
```
