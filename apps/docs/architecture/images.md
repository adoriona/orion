# Images

`<img src>` shows a picture. It can come from the UI's bundle or from the host.

## From the bundle

```tsx
import potion from "./icons/potion.png";

<img className="icon" src={potion} />;
```

- PNG only. `vite build` writes the imports to the bundle's `pictures/` folder; files in the UI's
  `public/` folder are copied into the bundle as they are and used by path
  (`src="/icons/sword.png"`).
- Paths are relative to the bundle folder and cannot leave it. A missing or broken file is logged
  once as a warning and the element takes no space.
- The picture's size is the element's intrinsic size. With only `width` or `height` set in CSS,
  the other side keeps the picture's ratio. Padding and `border-radius` apply.

## Read ahead of time

Bundle pictures are read on threads of their own. A frame waits only for the ones it draws, so a
screen never opens with holes, but large pictures on their first frame hold it. An `<img>` inside a
`display: none` is read too and nobody waits for it, as in a browser. Name the pictures of a screen
that way a little before it opens:

```tsx
<div style={{ display: "none" }}>
  <img src={map} />
</div>
```

A picture that was read stays, even when no element shows it.

## From the host

A `src` that starts with `host:` names a picture the host provides, for example a character
portrait it already has as a texture:

```tsx
<img className="coin" src="host:coin" />
```

The host registers it with `Ui::set_image(src, width, height, pixels)` (`orion_set_image` in C):

- With RGBA pixels, Orion uploads and draws it like a bundle picture.
- With no pixels, Orion only lays out the box, and the display list carries an image item with that
  id; the host draws its own texture there (`ORION_DRAW_KIND_IMAGE`).

`Ui::missing_images()` lists the pictures that an `<img>` or a style sheet names and nobody has
given yet, so a host can load them on demand.

## A piece of a picture

A sheet holds many icons in one file. `object-view-box` shows one of them, and gives the element
the size of that piece:

```css
.key {
  object-view-box: xywh(96px 0 32px 32px);
}
```

- `xywh(x y width height)` or `inset(top right bottom left)`, in pixels of the picture or `%` of
  its side. `none` shows the whole picture.
- A cell that comes from data goes in the element's own style:

  ```tsx
  <img src={icons} style={{ objectViewBox: "xywh(96px 0 32px 32px)" }} />
  ```

  Moving to a cell of the same size runs no
  layout, so an animated sprite is cheap.

- What falls outside the picture stays empty. The neighbours never bleed in, whatever the scale.

## Frames

`border-image` cuts a picture in nine: the corners keep their shape, the sides and the middle
stretch. One small drawing makes a frame of any size.

```css
.panel {
  border-image: url("./art/frame.png") 16 fill / 12px;
}
```

- The slices are pixels of the picture (no unit) or `%`. `fill` also draws the middle.
- The width after `/` is a length, a number that multiplies the border's width, or `auto` for the
  size of the slice. It takes no room in the layout: use `padding` for that.
- A path is relative to the style sheet, like an `import`. `url("/frames/panel.png")` is a file of
  `public/`, and `url("host:frame")` a picture of the host.
- The frame takes the place of the border, over `background-color`. `border-radius` does not cut it.
- The sides stretch. `repeat`, `round`, `space` and `border-image-outset` are not there yet.

## Tint

CSS has no property that multiplies a picture by a colour, so this one carries Orion's prefix:

```css
.gold .icon {
  -orion-tint: #ffd25e;
}
```

White leaves the picture as it is; a drawing in white and greys takes any colour. It applies to an
`<img>` and to the frame of `border-image`, it is not inherited, and `transition` can animate it.

`apps/gallery` (React) and `apps/gallery-vue` use the three together.

## Drawing

Image items come with the rest of the display list in paint order, each with the piece of the
picture to draw (`source`, in its pixels) and the colour that multiplies it. A frame is up to nine
of them. New pictures arrive once each
through `take_image_uploads` (`orion_take_image_uploads`), premultiplied, like glyph masks. The GPU
renderer keeps them in an atlas; the C++ example host samples them with the rounded clip.

## In the preview

The canvas preview fetches bundle pictures from the dev server and shows a flat 64 px square for
`host:` names. The DOM mode uses a real `<img>` and the browser's own
`object-view-box` (Chromium only) and `border-image`; it shows a tint with an SVG filter, without
its transition. With `image-rendering: pixelated` both modes look the same at whole sizes; at others the
browser takes the nearest pixel, without mixing the ones on an edge.

## Pixel pictures

A small picture drawn larger comes out soft. `image-rendering` keeps its pixels, as in a browser:

```css
.icon {
  width: 96px;
  image-rendering: pixelated;
}
```

- `auto`, the default, smooths. `pixelated` draws each pixel of the picture as a flat square. At a
  size that is not a whole multiple, only the screen pixel an edge crosses mixes two of them, so
  nothing shimmers when it moves.
- It is inherited, so one rule can cover a screen, and it applies to `<img>` and `border-image`.
- A host that draws the list reads `pixelated` in the image item; one that can only smooth may
  ignore it. In both cases it should keep its samples half a pixel inside `source`, or a line of the
  neighbour shows at the edge of a piece.

## Not yet

Other formats, `object-fit`, frames that
repeat their sides, and bitmap fonts.
