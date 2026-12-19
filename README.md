# Nicorrect

![Demo](.github/assets/main.gif)

Demo is filmed with Kooha, used Web Extension in Chromium Browser with site chatgpt.com.

## What is it

Nicorrect is an autocorrector. 

## Where I can test it

You can use several things:
1. TUI - Run `nicorrect -o`
2. Pass text in cli: `nicorrect "text to fix"`
3. API - run `nicorrect -s` and send a request to url (basic http://127.0.0.1:9123/) for fix endpoint (/fix).
4. Web Extension - Install extension in your browser (with developer mode on Chromium, or from Firefox Add-ons) (needs `nicorrect -s` enabled)
5. Site https://nicorrect.ininids.in.rs

## How && Why I built this

For this app, I was inspired by my phone’s keyboard. I got curious about how it corrects everything — from grammar to letters - perfectly. So I decided to try to create something similar to what computers do. To do this, I looked for autocorrect algorithms and found that there is an algorithm called SymSpell for autocorrect, which is apparently considered the fastest. I decided to implement it. Basically, it's all from autocorrecting that I could implement this week.

## Installation

For all types of usage you need nicorrect-cli:

### Build from source

Run `cargo build --release` on repo folder,
cli will appear on target/release/nicorrect.

Another option is run with `cargo run --release -- {options}`
to know all options run --help.

And you can install it in your system:
`cargo install --path .`
Now you can access nicorrect in every folder (if ~/.cargo/bin added to path)

### From GitHub Releases

Install from https://github.com/ininids/nicorrect/releases

### Web Extension


As Mozilla still didn't approve my project you have two options: [manifest.json](extension/manifest.json)
[README.md](README.md)

1. Chrome (and forks): Go to `chrome://extensions`, enable Developer Mode, then press Load Unpacked, and choose folder extension/
2. Firefox (and forks): Go to `about:debugging#/runtime/this-firefox`, Press Load Temporary add-on and choose extension/manifest.json.

// Mozilla now approved extension: https://addons.mozilla.org/addon/nicorrect/
## Web Extension Usage

Go to any site, write some text and press Alt + X

## API

API is easy:

POST  
```json
{
  "text": "My very cool txt that i need to fix"
}
```
And you will receive

```json
{
  "text": "My very cool text that i need to fix"
}
```

## Remote

Now you can use remote url in CLI with --remote. 
If you don't pass anything after --remote it will be default remote: https://nicorrect.ininids.hackclub.app hosted on Nest. And extension now also uses this remote instead of localhost.

## Credits

Some credits to creator of SymSpell algorithm - Wolf Carbe.
Thanks!

## License

This Project is licensed under GPLv3.

And as always...

# Thanks for checking out!