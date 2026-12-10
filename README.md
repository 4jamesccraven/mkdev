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
### Easy to Template
Configure shell commands to make your recipes more dynamic! Text surrounded by double curly braces is replaced with the corresponding output. This example uses the configs default substitutions (see below)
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
<details>
 <summary>Default Config</summary>

  ```toml
  [subs]
  user = "whoami"
  name = "mk::name"   # The value of the name argument in `mk evoke --name <RECIPE>`
  dir = "mk::dir"     # The directory that the recipe is being built in
  year = "date +%Y"
  month = "date +%m"
  day = "date +%d"
  ```
 
</details>

### Conceptually Simple
mkdev's project templates (recipes) are simple TOML files that can be parsed by external tools and even read if you're brave!
You never even have to see these files if you don't want to, though; mkdev handles all the recipe data for you.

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

### Easy to Edit
You can easily inspect and edit recipes with mkdev's built in recipe editor.

Try it out:
```sh
mk alter my-recipe
```
<details>
 <summary>Editor Preview</summary>
 
 ```
 $ mk alter python::script
 > Select the option to inspect/edit Add a file or directory
 > Current Value:
   python::script
   └── script.py
 > Path for the new content: pyproject.toml
 > File
 
 > Select the option to inspect/edit Quit
 ? You have unsaved changes.  
 > Save changes and exit
   Exit without saving
   Cancel
 ```

</details>

### Easy to Organise
Recipes automatically group themselves based on a simple C++/Rust-like namespace syntax:
```sh
mk imprint python::script   # Recipe `script`  belonging to namespace `python`
mk imprint python::library  # Recipe `library` belonging to namespace `python`
mk list --no-description
```
Output:
```
--- python ---
library (Python)
script (Python)
```

### But Wait, There's More!
- **Built with UX in mind** — mkdev ships with shell completions, man pages, and a deluge of coloured help messages!
- **Designed with Scripting in Mind** — with easy conversions to JSON, TOML, Nix, or even null-separated lists, mkdev is a breeze to script around or incorporate into shell aliases.
- **Back-ups, Integrity Checks, and Other Low-Level Tooling** — mkdev comes with several commands to debug your recipes or pass them along to other programs!
- **Actively Developed** — more features are coming soon...

Contributing
------------
I would be happy to receive both issues and PRs so long as they are written by a human. I'm not anti-LLM per se, but this is a passion project,
and I want to keep it hand-crafted. You can work _in conjunction_ with LLMs (as I do), but I don't want vibe-coded slop.

Contributors must agree to the terms outline [here](https://github.com/4jamesccraven/mkdev/wiki/Contribution-Licensing-Information).

License
-------
#### Source Code
mkdev is free software: you can redistribute it and/or modify
it under the terms of the GNU General Public License as published by
the Free Software Foundation, either version 3 of the License, or
(at your option) any later version. See the full license text for details.

### Logo
Copyright © 2026 James C. Craven. All rights reserved.

All rights to the logo are reserved by me. No permission is granted to reproduce, modify, redistribute, or otherwise use the logo except where permitted by applicable law or with prior written permission.
