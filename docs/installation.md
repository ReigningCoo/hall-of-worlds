---
title: Installation
nav_order: 1
parent: Client
---

# Installation

There is no finished release yet, but every day something changed there is a nightly build of everything, on the project's GitHub [Releases](https://github.com/ReigningCoo/hall-of-worlds/releases) page: the newest **Nightly** is at the top, with a file for each system named with its date. The ways to play are below.

## In a browser

Nothing to install: open the address of a server that serves the web client. The browser version always plays on that server, so it needs one to be running (see [Hosting a server](hosting/)).

## The native client

The native client runs on Windows, macOS and Linux, and includes a server for single player. Download it from the newest **Nightly** on the Releases page (`hall-of-worlds-Windows-…`, `hall-of-worlds-macOS-…` or `hall-of-worlds-Linux-…`) and unpack it, or build it from source:

1. Follow the one-time setup in the project's [README](https://github.com/ReigningCoo/hall-of-worlds#one-time-setup-windows).
2. Run `cargo xtask package`. The first build takes a while.
3. Run `hall-of-worlds` from `target/package/`, keeping the `assets` folder beside it.

Single player starts straight away. To join a server instead, see [Connecting a native client](hosting/#connecting-a-native-client).

On a Mac, `cargo xtask package` makes `hall-of-worlds.dmg` in `target/package/` instead: open it and drag Hall of Worlds into Applications. The project's own builds are signed and checked by Apple, so macOS opens them like any downloaded app. The same app runs on Apple silicon and Intel Macs, with macOS 11 or newer.

## Android

The Android app runs on phones and tablets with Android 12 or newer, in landscape. It plays single player on the device, or connects to a server with Connect... in the menu. Its single-player game can't be opened to others.

It isn't in the Play Store yet, so it is installed by hand (sideloaded):

1. On the project's GitHub [Releases](https://github.com/ReigningCoo/hall-of-worlds/releases) page, download the newest **Nightly**'s `hall-of-worlds-Android-….apk` (named with the date).
2. Copy the APK to the phone or tablet, or download it there, and open it.
3. Android asks whether to allow installing apps from where you opened it (the Files app or the browser). Allow it, then go back and install.

A newer APK installs over the old one and keeps your saves. If Android says the app conflicts with one already installed, the new one was signed with a different key: uninstall the old one first, which deletes its saves.

When you switch away from the game, single player pauses and saves, and the music stops until you come back.

## iOS

There is an iOS app for iPhones and iPads, but it can't be installed yet: it isn't signed, which iOS needs for any app outside the App Store.

## A server

The simplest way is the published Docker image, `ghcr.io/reigningcoo/hall-of-worlds:latest`, which also serves the web client. See [Hosting a server](hosting/).

`cargo xtask package` also builds the server on its own, as `hall-of-worlds-server` (on a Mac, beside the app in the `.dmg`).
