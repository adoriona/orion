# Images

`<img src>` shows a picture. It can come from the UI's bundle or from the host.

## From the bundle

```tsx
import potion from "./icons/potion.png";

<img className="icon" src={potion} />;
```

- PNG only. Imports are inlined by Vite as `data:image/png;base64` URLs; files in the UI's
  `public/` folder are copied into the bundle as they are and used by path
  (`src="/icons/sword.png"`).
- Paths are relative to the bundle folder and cannot leave it. A missing or broken file is logged
  once as a warning and the element takes no space.
- The picture's size is the element's intrinsic size. With only `width` or `height` set in CSS,
  the other side keeps the picture's ratio. Padding and `border-radius` apply.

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

`Ui::missing_images()` lists the `src` values that have no picture yet, so a host can load them on
demand.

## Drawing

Image items come with the rest of the display list in paint order. New pictures arrive once each
through `take_image_uploads` (`orion_take_image_uploads`), premultiplied, like glyph masks. The GPU
renderer keeps them in an atlas; the C++ example host samples them with the rounded clip.

## In the preview

The canvas preview fetches bundle pictures from the dev server and shows a flat 64 px square for
`host:` names. The DOM mode uses a real `<img>`.

## Not yet

Other formats, sprite-sheet cells (`object-view-box`), `image-rendering: pixelated` (the GPU
filters linearly), nine-slice panels and bitmap fonts.
