---
title: Saint's Mile Handbook
description: Design bible, production guide, and implementation reference for Saint's Mile
sidebar:
  order: 0
---

Saint's Mile is a frontier JRPG for the adults who loved those games first. This handbook contains the player's guide and the complete design reference behind the game — from product thesis and combat systems through implementation contracts.

## Chapter directory

All ten guides in the handbook, grouped from first launch through production architecture:

<div class="sm-dir-grid">
  <div class="sm-dir-card">
    <h3>Start &amp; Play</h3>
    <ul>
      <li><a href="./beginners/">Beginner's Guide</a> — install, pre-built binaries, controls, and your first hour</li>
      <li><a href="./troubleshooting/">Troubleshooting</a> — build errors, terminal setup, and platform fixes</li>
      <li><a href="./faq/">FAQ</a> — gameplay, saves, terminals, modding, and contributing</li>
    </ul>
  </div>
  <div class="sm-dir-card">
    <h3>Design Foundation</h3>
    <ul>
      <li><a href="./product-thesis/">Product Thesis</a> — what the game is, who it's for, what it must never become</li>
      <li><a href="./combat/">Combat System</a> — party-based JRPG spine with frontier expression</li>
      <li><a href="./party/">The Party</a> — six characters, six roles, six frontier truths</li>
    </ul>
  </div>
  <div class="sm-dir-card">
    <h3>The Campaign</h3>
    <ul>
      <li><a href="./chapters/">Chapter Guide</a> — Prologue + 15 chapters across four life phases</li>
      <li><a href="./opening-arc/">Opening Arc</a> — Prologue through Chapter 2: the sequence that proves the thesis</li>
    </ul>
  </div>
  <div class="sm-dir-card">
    <h3>Production &amp; Contracts</h3>
    <ul>
      <li><a href="./build-constitution/">Build Constitution</a> — anti-drift laws and runtime contracts</li>
      <li><a href="./implementation/">Implementation Guide</a> — milestones, success tests, and build order</li>
    </ul>
  </div>
</div>

## The Core Promise

A weathered frontier road story with sharp banter, real consequences, and just enough mystery to make the horizon feel haunted. Built for the generation that grew up on 90s classics.

## Status

**v1.0.3 — Shipped.** Full campaign implemented (Prologue + 15 chapters across four life phases). Combat engine, standoff system, pressure encounters, state management, RON save/load, word-wrapped terminal prose, and ratatui TUI presentation layer all live on [crates.io](https://crates.io/crates/saints-mile) and [GitHub Releases](https://github.com/mcp-tool-shop-org/saints-mile/releases).
