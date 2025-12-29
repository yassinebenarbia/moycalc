# ./estimates
This folder contains an example of three files (TOML, JSON, YAML) of the "estimated" evaluation of some materials in term of probabilistic functions/parameters.
# ./material
This folder contain an example of three files (TOML, JSON, YAML) of the evaluated "materials" along with their respective coefficient for each exam(s) and/or test(s).
# ./predictions
This folder contain an example of three files (TOML, JSON, YAML) of an "exact" evaluation of each of the material exam(s) and/or test(s).

# Examples
Usage examples of `moycalc`:
```bash
moycalc predict  --materials ./examples/material/material.toml --scores ./examples/estimates/estimate.toml --output-format toml
```
```bash
moycalc calculate  --materials ./examples/materia l/material.toml --scores ./examples/scores/scores.toml 
```
