Create Python bindings
https://claude.ai/chat/b56ac3ba-ff66-4db4-8297-5298f9c80a55
https://chat.deepseek.com/a/chat/s/641f5d15-ae88-4654-978d-60fdd6e49516
https://gemini.google.com/app/de6e21973138b4be
https://grok.com/c/2a1ebfc8-0a7e-4a2e-8e2d-76b98dec9c2f

Add ability to add non-strings (or add instructions in python module to convert to string for use in rust objects that take serializable inputs
https://claude.ai/chat/5f6339af-c574-4a7b-8b82-565bc888e40d

- rewrite as canonical rust
  - https://chat.deepseek.com/a/chat/s/aae35f6a-e1ff-4a1f-9056-6506d8969dc5
  - https://grok.com/c/abea93f2-41d7-40b9-96c6-128741cbcfde
  - https://gemini.google.com/app/94b863190c193c4d
  - Use result and option types from Python
    - https://chat.qwen.ai/c/26ff7673-6a7f-4c38-af04-5dac6a1ca443

TODO
  - Binary search
    - have function argument for whether vector has been sorted
    - accept anything that implements trait Ord
    - add tests
    - pass python objects with \_\_le\_\_, \_\_ge\_\_, \_\_lt\_\_, \_\_lt\_\_
      - check if an object implements the min
    - modify python bindings to accept equivalent of ordered type
  - Bloomfilter
    - modify docstrings and include examples
  - Singly linked list
    - API
      - new
      - insert
      - remove
      - reverse
  - Python bindings
    - surface docstrings
    - surface signatures

Notes to be added:
- `pub use binary_search::binary_search;` - Re-exports the binary_search function from the binary_search module at the module level, making it accessible as algos::binary_search instead of requiring algos::binary_search::binary_search. This allows a python import like 
  ```
  from pyrads import algos as al
  vec = [1,2,3,4,5,6]
  print(al.binary_search(vec, 5))
  ```