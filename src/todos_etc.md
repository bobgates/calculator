# To do

1. ~~Get push on new number sorted out: when a new number is typed, sometimes it is pushed, sometimes not. I need to figure this out~~

- sometimes the shift key works, sometimes not - more like it returns two clicks, so Sqrt, x^2 rather than just the shifted form, which is a problem. Fixed 09:22 24/12/26

- It wasn't really fixed and remains thorn in my side.

1. ~~It fails when it entering something just after a result of a calculation: It ovrewrites rather than popping (duplicate)~~
1. ~~Shift: test with and without and hold down for long.~~

1. ~~Fix backspace so that it ends in calculate rather than edit.~~ 

1. ~~Implement annunciators~~

Test list. Need to fix this (again):
'warning: linker stderr: rust-lld: address (0x1000013c) of section .text is not a multiple of alignment (8)'

Replace:
/* _stext = ADDR(.start_block) + SIZEOF(.start_block);*/
with
_stext = ALIGN(ADDR(.start_block) + SIZEOF(.start_block), ALIGNOF(.text));

in the file 'memory.x' in the root of the Rust project.







