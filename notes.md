Create Python bindings
https://claude.ai/chat/b56ac3ba-ff66-4db4-8297-5298f9c80a55
https://chat.deepseek.com/a/chat/s/641f5d15-ae88-4654-978d-60fdd6e49516
https://gemini.google.com/app/de6e21973138b4be
https://grok.com/c/2a1ebfc8-0a7e-4a2e-8e2d-76b98dec9c2f

Add ability to add non-strings (or add instructions in python module to convert to string for use in rust objects that take serializable inputs
https://claude.ai/chat/5f6339af-c574-4a7b-8b82-565bc888e40d



[tool.uv.sources]
pyrads = { path = "dist/pyrads-0.1.0-cp3-cp313-manylinux_2_34_x86_64.whl" }





[tool.maturin]
features = ["pyo3/extension-module"]