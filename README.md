![image](./logo/mkdev-logo.svg)
<div align="center">

 ![image](https://img.shields.io/badge/release-3.6.0-orange?color=F1920D)
 [![image](https://img.shields.io/badge/wiki-🔗-orange?color=F1920D)](https://github.com/4jamesccraven/mkdev/wiki)
 ![image](https://img.shields.io/badge/license-GPLv3_or_later-orange?color=F1920D)
 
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
> See [this wiki page](https://github.com/4jamesccraven/mkdev/wiki/Installing)
> for full details on all the above methods, and more.

> [!WARNING]
> Prior to v3.6.0, the `main` branch was a stable branch. **This is no longer
> the case**! I make no guarantees about stability for the `main` branch at any
> given time.
>
> The old development branch, `next`, will not be deleted immediately, but it
> may be in the future.
>
> Use one of the following:
>
> **Stable**
> ```nix
> inputs.mkdev.url = "github:4jamesccraven/mkdev?ref=stable";
> ```
> **Dev (Use with Caution!)**
> ```nix
> inputs.mkdev.url = "github:4jamesccraven/mkdev";
> ```


### Example Usage
<details>
<summary>Expand Example Usage</summary>

This quick walkthrough will teach you how to use mkdev to make a template for
meeting notes. This workflow can easily be reapplied to any use case, however,
not just notes.

See [the wiki](https://github.com/4jamesccraven/mkdev/wiki) for more details or
further examples of recipes and workflows that mkdev enables.

#### Creating the Staging Area
To begin a new recipe, let's make a new, empty directory, and start there:
```sh
mkdir -p "$HOME/notes-recipe"
cd "$HOME/notes-recipe"
```
The location of this staging area is arbitrary; feel free to make it elsewhere,
e.g., `/tmp` or `~/Desktop`.

#### Adding Content
The new directory represents the contents of the recipe. Any files[^1] or
directories we add here will be included in the recipe when we create it. Let's
add the templates for our notes. Open your favourite text editor like so:
```sh
vim '{{name}}.md' # or nano, emacs; whatever you prefer
```

Then copy this text into the file you just opened, and save it:
```md
# {{name}}
# {{day}}/{{month}}/{{year}}
Lorem Ipsum Sum
``` 

[^1]: Not _all_ paths are included by default. Dotfiles (beginning with `.`)
    are ignored, as well as anything listed in a `.gitignore` or a `.ignore`
    file in the same directory. In this case, we only have one file, so none of
    this applies.

#### Creating the Recipe
Now we can save our work! In mkdev, creating a new recipe is called
_imprinting_ and it can be done like so:[^2]
```sh
mk imprint \
    --description "Template for meeting notes."  \
    meeting-notes
```
The description is optional, but recommended. Recipes will work without them,
but they may display strangely. You can fully opt out of descriptions in the
config, if you like.

After imprinting the recipe, mkdev will confirm that the recipe was saved and
display the path to its underlying file. You don't need to interact with this
file directly; mkdev manages it for you.

[^2]: The CLI also accepts "clone," in case the name "imprint" is too weird for
    your tastes. You'll find most of mkdev's commands have some form of alias
    to make using it easier.

#### Viewing Our Recipes
Now that the recipe is saved, it becomes a part of mkdev's collection, the
recipe store. We can view what's in our store at any time by running `mk list`.
Let's do it now to make sure our notes recipe is saved:
```sh
mk list
```
Output:
```
meeting-notes (Markdown)
  Template for meeting notes.
```
Notice that in addition to the name, mkdev inferred what kinds of file formats
are in the recipe and stored that as well!

Besides viewing what recipes are available to us, we can see what's in the
recipe. If we run `mk list meeting-notes`, mkdev will tell you the names of the
files inside the recipe:
```
meeting-notes
└── {{name}}.md
```

#### Using the Recipe
When we're ready to instantiate the recipe, in a process called _evocation_:
```sh
mk evoke --name 'Board Meeting' meeting-notes
```
This will create a new file from our recipe. Since the recipe contained one
file, `{{name}}.md`, the file name gets expanded to `'Board Meeting.md'`, and
that file gets created with these contents:
```
# Board Meeting
# 18/12/2026
Lorem Ipsum Sum
```
The `{{name}}` placeholder we've been using is supplied by the config, and it
evaluates to whatever string we pass to `--name` during `mk evoke`. The date
components are likewise supplied from config by running the external `date`
command at evocation time.

To learn more about the config you can run `man 5 mkdev-config` or `mk info
config`.

</details>

Features
--------
### Easy to Template
Configure shell commands to make your recipes more dynamic! Text surrounded by
double curly braces is replaced with the corresponding output. This example
uses the configuration's default substitutions (see below)
![image](https://raw.githubusercontent.com/4jamesccraven/mkdev-branding/main/assets/substitutions.gif)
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
mkdev's project templates (recipes) are just [TOML](https://toml.io) files that
you can parse with external tools and even read if you're brave! You never even
have to see these files if you don't want to, though; mkdev handles all the
recipe data for you.

Here's a **real** recipe that I have in my config to generate a bash script[^3]:
```toml
name = "shellscript"             # Unique identifier for the recipe

description = "A shell script"   # Descriptions are optional, user-facing
                                 #     description of what the recipe does

[[contents]]                     # The recipe content data
name = "{{name}}"
content = "#!/usr/bin/env bash"

[[languages]]                    # Language Metadata is auto-generated,
name = "Shell"                   #     and can be ignored via config
colour = [137, 224, 81]
```
[^3]: This is slightly cleaned and reorganised because mine is
    machine-generated, but the data is the same.

### Easy to Edit
You can easily inspect and edit recipes with mkdev's built in recipe editor.
![image](https://raw.githubusercontent.com/4jamesccraven/mkdev-branding/main/assets/alter.gif)

</details>

### Easy to Organise
Recipes automatically group themselves based on a simple C++/Rust-like namespace syntax:
![image](https://raw.githubusercontent.com/4jamesccraven/mkdev-branding/main/assets/namespaces.gif)

### But Wait, There's More!
- **Built with UX in mind** — mkdev ships with shell completions, man pages,
  and a deluge of colourful help messages!
- **Tailor-made for scripting** — with easy conversions to JSON, TOML, Nix, or
  even null-separated lists, mkdev is a breeze to script around or incorporate
  into shell aliases.
- **Back-ups, Integrity Checks, and Other Low-Level Tooling** — mkdev comes
  with several commands to debug your recipes or pass them along to other
  programs!
- **Actively Developed** — more features are coming soon...

Contributing
------------
I would be happy to receive both issues and PRs so long as they are written by
a human. I'm not anti-LLM per se, but this is a passion project, and I want to
keep it hand-crafted. You can work _in conjunction_ with LLMs (as I do), but I
don't want vibe-coded slop.

Contributors must agree to the terms outlined
[here](https://github.com/4jamesccraven/mkdev/wiki/Contribution-Licensing-Information).

License
-------
#### Source Code
mkdev is free software: you can redistribute it and/or modify
it under the terms of the GNU General Public License as published by
the Free Software Foundation, either version 3 of the License, or
(at your option) any later version. See the full license text for details.

#### Logo
Copyright © 2026 James C. Craven. All rights reserved.

All rights to the logo are reserved by me. No permission is granted to
reproduce, modify, redistribute, or otherwise use the logo except where
permitted by applicable law or with prior written permission.
