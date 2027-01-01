# File pages

Each JSON sample pairs a native call's input and display publications with its evaluated page. The project root and fixture names are invented. The tool named `apply_patch` on older calls is published as `patch` now. The other requested tools (`ast_search`, `ast_replace`, `inspect`, `delete`, and `move`) do not publish display records or pages today.

Read the detail first, then the record. `root` is the project folder; `root_computer` is the computer's CortexKit id from service registration. It is absent if the registration did not supply a valid id. `absolutePath` and `absoluteFolder` are native, outside-project spellings that supplement the existing project-relative `path` and `folder` fields. Long paths stay whole in detail even when they cannot fit the record field. A result row's `path` can use either spelling.

`open` contains `file:` followed by the raw path with no line suffix or escaping. Look for `n` on a match line and `line` on outline and zoom symbol rows. Web, issue, pull request, and revision references are not links to local files. Read and zoom still show their code. The grep, search, glob and outline pages show the plain reply below the list, too, unless the detail says `wholeOutput: true` and nothing was cut. AFT says it only when the list holds everything that the reply says. Notes, matches that are only counted, grouped listings, a folder outline and most searches therefore keep their text. A missing `wholeOutput` means "not known", never "whole".

The `tool-views-check/` subdirectory contains the matching exports from `export_occipital_check_inputs`, ready for the published checker. The extra samples show grep with three files and with a cut detail, outline with a folder, and read with an admitted outside-project file.

[Storage measurements](store-size.md) show how many display bytes ten repository calls add.

`read.json` is the case without a computer id (`root_computer` is absent), so an app offers no way to open its file. `read-outside-project.json` has the id.
