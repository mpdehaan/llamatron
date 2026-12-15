// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The templates of the screenshots' SVG, each filled by name: written by hand rather than by a serializer, by the
//! user's waiver.

/// The title a screenshot's window carries: the program's name.
pub const SCREENSHOT_TITLE: &str = "llamatron";
/// A text style's fill color.
pub(crate) const SVG_FILL_RULE: &str = "fill: {color}";

/// A run of text's background, a rectangle of its color.
pub(crate) const SVG_BACKGROUND_RECT: &str = "<rect fill=\"{color}\" x=\"{x}\" y=\"{y}\" width=\"{width}\" height=\"{height}\" shape-rendering=\"crispEdges\"/>";

/// A run of text, of a style's class, clipped to its line.
pub(crate) const SVG_TEXT: &str = "<text class=\"{id}-r{number}\" x=\"{x}\" y=\"{y}\" textLength=\"{width}\" clip-path=\"url(#{id}-line-{line})\">{text}</text>";

/// The clip of one line of the screen.
pub(crate) const SVG_LINE_CLIP: &str = "<clipPath id=\"{id}-line-{line}\">\n    <rect x=\"0\" y=\"{y}\" width=\"{width}\" height=\"{height}\"/>\n            </clipPath>";

/// The window around the screen: its frame, its title and its three buttons.
pub(crate) const SVG_WINDOW: &str = "<rect fill=\"{background}\" stroke=\"rgba(255,255,255,0.35)\" stroke-width=\"1\" x=\"{margin}\" y=\"{margin}\" width=\"{width}\" height=\"{height}\" rx=\"8\"/><text class=\"{id}-title\" fill=\"{foreground}\" text-anchor=\"middle\" x=\"{middle}\" y=\"{top}\">{title}</text>\n            <g transform=\"translate(26,22)\">\n            <circle cx=\"0\" cy=\"0\" r=\"7\" fill=\"#ff5f57\"/>\n            <circle cx=\"22\" cy=\"0\" r=\"7\" fill=\"#febc2e\"/>\n            <circle cx=\"44\" cy=\"0\" r=\"7\" fill=\"#28c840\"/>\n            </g>\n        ";

/// The whole SVG: its fonts, the classes of its styles, its clips, the window and the screen's text.
pub(crate) const SVG_PAGE: &str = "<svg class=\"rich-terminal\" viewBox=\"0 0 {view_width} {view_height}\" xmlns=\"http://www.w3.org/2000/svg\">
    <!-- Generated with Rich https://www.textualize.io -->
    <style>

    @font-face {{
        font-family: \"Fira Code\";
        src: local(\"FiraCode-Regular\"),
                url(\"https://cdnjs.cloudflare.com/ajax/libs/firacode/6.2.0/woff2/FiraCode-Regular.woff2\") format(\"woff2\"),
                url(\"https://cdnjs.cloudflare.com/ajax/libs/firacode/6.2.0/woff/FiraCode-Regular.woff\") format(\"woff\");
        font-style: normal;
        font-weight: 400;
    }}
    @font-face {{
        font-family: \"Fira Code\";
        src: local(\"FiraCode-Bold\"),
                url(\"https://cdnjs.cloudflare.com/ajax/libs/firacode/6.2.0/woff2/FiraCode-Bold.woff2\") format(\"woff2\"),
                url(\"https://cdnjs.cloudflare.com/ajax/libs/firacode/6.2.0/woff/FiraCode-Bold.woff\") format(\"woff\");
        font-style: bold;
        font-weight: 700;
    }}

    .{id}-matrix {{
        font-family: Fira Code, monospace;
        font-size: {char_height}px;
        line-height: {line_height}px;
        font-variant-east-asian: full-width;
    }}

    .{id}-title {{
        font-size: 18px;
        font-weight: bold;
        font-family: arial;
    }}

    {styles}
    </style>

    <defs>
    <clipPath id=\"{id}-clip-terminal\">
      <rect x=\"0\" y=\"0\" width=\"{clip_width}\" height=\"{clip_height}\" />
    </clipPath>
    {clips}
    </defs>

    {window}
    <g transform=\"translate({left}, {down})\" clip-path=\"url(#{id}-clip-terminal)\">
    {backgrounds}
    <g class=\"{id}-matrix\">
    {matrix}
    </g>
    </g>
</svg>
";
