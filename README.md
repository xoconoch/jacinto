<div id="header" align="center">
    <img src="logo.svg" width="400px" />
    <h1>Jacinto</h1>
</div>

[![Jacinto Binaries](https://github.com/xoconoch/jacinto/actions/workflows/binaries.yml/badge.svg)](https://github.com/xoconoch/jacinto/actions/workflows/binaries.yml)
[![Website](https://github.com/xoconoch/jacinto/actions/workflows/build_web.yml/badge.svg)](https://github.com/xoconoch/jacinto/actions/workflows/build_web.yml)
[![Checks](https://github.com/xoconoch/jacinto/actions/workflows/just_checks.yml/badge.svg)](https://github.com/xoconoch/jacinto/actions/workflows/just_checks.yml)
[![Crates.io](https://img.shields.io/crates/v/jacinto-ls)](https://crates.io/crates/jacinto-ls)
![NPM Version](https://img.shields.io/npm/v/jacinto.js)
![Downloads](https://img.shields.io/github/downloads/xoconoch/jacinto/total?label=Binary+Downloads)
![Obsidian Plugin Downloads](https://img.shields.io/github/downloads/xoconoch/jacinto-obsidian-plugin/total?label=Obsidian+Plugin+Downloads)

Jacinto is an English grammar checker designed to be _just right._
I created it after years of dealing with the shortcomings of the competition.

Grammarly was too expensive and too overbearing.
Its suggestions lacked context, and were often just plain _wrong_.
Not to mention: it's a privacy nightmare.
Everything you write with Grammarly is sent to their servers.
Their privacy policy claims they don't sell the data, but that doesn't mean they don't use it to train large language models and god knows what else.
Not only that, but the round-trip-time of the network request makes revising your work all the more tedious.

LanguageTool is great, if you have gigabytes of RAM to spare and are willing to download the ~16GB n-gram dataset.
Besides the memory requirements, I found LanguageTool too slow: it would take several seconds to lint even a moderate-size document.

That's why I created Jacinto: it is the grammar checker that fits my needs.
Not only does it take milliseconds to lint a document, take less than 1/50th of LanguageTool's memory footprint,
but it is also completely private.

Jacinto is even small enough to load via [WebAssembly.](https://writewithjacinto.com)

## Language Support

Jacinto currently only supports English, but the core is extensible to support other languages, so we welcome contributions that allow for other language support.

## Performance Issues

We consider long lint times bugs.
If you encounter any significant performance issues, please create an issue on the topic.

If you find a fix to any performance issue, we would appreciate the contribution.
Just please make sure to read [our contribution guidelines first.](https://writewithjacinto.com/docs/contributors/introduction)

## Links

- [Frequently Asked Questions](https://writewithjacinto.com/#faqs)
- [Obsidian Documentation](https://writewithjacinto.com/docs/integrations/obsidian)
- [`jacinto-ls` Documentation](https://writewithjacinto.com/docs/integrations/language-server)
- Supported Editors' Documentation
  - [Visual Studio Code](https://writewithjacinto.com/docs/integrations/visual-studio-code)
  - [Neovim](https://writewithjacinto.com/docs/integrations/neovim)
  - [Helix](https://writewithjacinto.com/docs/integrations/helix)
  - [Emacs](https://writewithjacinto.com/docs/integrations/emacs)
  - [Zed](https://writewithjacinto.com/docs/integrations/zed)
- [`jacinto.js` Documentation](https://writewithjacinto.com/docs/jacintojs/introduction)
- [Official Discord Server](https://discord.com/invite/JBqcAaKrzQ)

## Huge Thanks

This project would not be possible without the hard work from those who [contribute](https://writewithjacinto.com/docs/contributors/introduction).

<a href="https://github.com/xoconoch/jacinto/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=xoconoch/jacinto" />
</a>

Jacinto's logo was designed by [Lukas Werner](https://lukaswerner.com/).
