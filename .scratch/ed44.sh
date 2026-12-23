set -e
perl -0pi -e 's/            \} else if b\.amounts\.is_empty\(\) \{\n                Value::Int\(0\)\n            \} else \{\n                Value::Balance\(b\.clone\(\)\)\n            \};/            } else {\n                \/\/ fn_quantity: a balance of several commodities has no quantity\n                Value::Int(0)\n            };/' /work/rust/src/cmds.rs
