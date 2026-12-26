#Starting a Rust Pico project:

1. Make sure probe-rs is installed:
	```cargo install probe-rs-tools --locked --force --git https://github.com/probe-rs/probe-rs --rev b2562d9b9bfba8fc6c690eff9d7cb565c777041d```

2. Clone the Quick start project

	```git clone https://github.com/ImplFerris/pico2-quick```


3. Rename the pico2-quick project and go into it.

4. I think you should be good to go.


#Issues around embedded 

	```https://users.rust-lang.org/t/rust-no-std-find-why-global-memory-allocator-is-required/77679/2```


1.  no global memory allocator found but one is required; link to std or add `#[global_allocator]` to a static item that implements the GlobalAlloc trait

Some advice: use ```cargo vendor``` to get all the vendors to your project, then use a search tool (ripgrep) to search that tree for external crate alloc. That’ll show you all the things you’re using that need a global memory allocator.

Another approach is to add a stub allocator that allocates null and panics on deallocate. The panic on deallocate works because GlobalAlloc specifies that a null returned from alloc indications an allocation failure, so dealloc should never be called.


This has a reasonable section on global statics: 		```https://docs.rust-embedded.org/book/concurrency/index.html?highlight=global#global-mutable-data```

#Keylogger
There’s a key logger in ```/Users/Declan/code/```keylogger that logs to a log on the desktop. Start it to log keys. To start the logger:
- ```sudo /Users/declan/Documents/code/keylogger/keylogger```
- It doesn’t record text that is cut and pasted…
- The output goes to ```/Users/Declan/Desktop/keystroke.log```

It looks a bit dodgy because it doesn’t correct for cursor usage and doesn’t log text that is pasted.

Anyway, it should help my memory a bit…

#Embedded issues

1. When using the VS Code RTT terminal, it does not process ```\n```. I gave up on trying to sort that one out - lot's of advice out there, none of it really worked. It seems too ingrained in my choice of tooling and the way MacOs works.







