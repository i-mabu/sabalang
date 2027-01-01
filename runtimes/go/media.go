// 📌 メディア生成・加工（make_image / process_image 等）
// 💡 dry-run / テストは決定的な記述子、実接続は作業ディレクトリ内の
// 💡 相対パスへ実ファイルを書く（Python版 media.py の範囲）
package main

import (
	"fmt"
	"image"
	"image/color"
	"image/gif"
	"image/jpeg"
	"image/png"
	"math"
	"os"
	"path/filepath"
	"strconv"
	"strings"
)

// 💡 メディア組み込みかどうか
func isMediaBuiltin(name string) bool {
	switch name {
	case "make_image", "process_image", "overlay_image",
		"frame_image", "make_quote_image", "image_info":
		return true
	}
	return false
}

// 💡 オプション引数を取り出す
func mediaOptions(args []interface{}, index int) map[string]interface{} {
	if len(args) > index {
		if options := obj(args[index]); options != nil {
			return options
		}
	}
	return map[string]interface{}{}
}

// 💡 対象の寸法（記述子の width / height、無ければ合成PNGの64x64）
func mediaSourceDims(source interface{}) (int, int) {
	if record := obj(source); record != nil {
		width := int(toNumber(record["width"]))
		height := int(toNumber(record["height"]))
		if width > 0 && height > 0 {
			return width, height
		}
		label := toText(record["filename"])
		if label == "" {
			label = toText(record["path"])
		}
		if strings.HasSuffix(strings.ToLower(label), ".png") {
			return 64, 64
		}
		return 0, 0
	}
	if strings.HasSuffix(
		strings.ToLower(toText(source)), ".png") {
		return 64, 64
	}
	return 0, 0
}

// 💡 Python round と同じ偶数丸め
func mediaRound(value float64) int {
	return int(math.RoundToEven(value))
}

// 💡 ファイル記述子を作る（Python版 ir_vm._media_builtin と同じ形）
func mediaFileDescriptor(path string, width, height int,
	options map[string]interface{}) *ordered {
	filename := filepath.Base(
		strings.TrimRight(strings.ReplaceAll(path, "\\", "/"), "/"))
	if filename == "." || filename == "/" || filename == "" {
		filename = "file"
	}
	spoiler := options["spoiler"] == true
	if spoiler && !strings.HasPrefix(filename, "SPOILER_") {
		filename = "SPOILER_" + filename
	}
	extension := strings.TrimPrefix(
		strings.ToLower(filepath.Ext(filename)), ".")
	contentTypes := map[string]string{
		"png": "image/png", "jpg": "image/jpeg",
		"jpeg": "image/jpeg", "gif": "image/gif",
		"webp": "image/webp", "bmp": "image/bmp"}
	contentType := contentTypes[extension]
	if contentType == "" {
		contentType = "application/octet-stream"
	}
	return newOrdered(
		"id", "dry-run-attachment", "name", filename,
		"filename", filename, "url", path, "size", float64(0),
		"spoiler", spoiler, "path", path,
		"width", float64(width), "height", float64(height),
		"content_type", contentType)
}

// 💡 額縁の総寸法（media.frame_image_bytes の寸法計算と同じ）
func frameDims(innerW, innerH int,
	options map[string]interface{}) (int, int, error) {
	style := strings.ToLower(toText(options["style"]))
	if style == "" {
		style = "gold"
	}
	switch style {
	case "gold", "wood", "black", "white", "silver",
		"金", "木", "黒", "白", "銀":
	default:
		return 0, 0, fmt.Errorf(
			"frame_image の style は gold（金）、wood（木）、" +
				"black（黒）、white（白）、silver（銀）の" +
				"どれかです。")
	}
	targetW := int(toNumber(options["width"]))
	if targetW > 0 && innerW > 0 && targetW != innerW {
		innerH = mediaRound(
			float64(innerH) * float64(targetW) / float64(innerW))
		if innerH < 1 {
			innerH = 1
		}
		innerW = targetW
	}
	frameW := int(toNumber(options["frame_width"]))
	if frameW == 0 {
		frameW = mediaRound(float64(innerW) * 0.062)
		if frameW < 20 {
			frameW = 20
		}
		if frameW > 76 {
			frameW = 76
		}
	}
	mat := mediaRound(float64(frameW) * 0.55)
	if mat < 10 {
		mat = 10
	}
	scale := float64(innerW) / 800
	if scale < 0.5 {
		scale = 0.5
	}
	plateLines := 0
	if toText(options["title"]) != "" {
		plateLines++
	}
	if toText(options["author"]) != "" {
		plateLines++
	}
	bottomW := frameW
	if plateLines > 0 {
		plate := 52.0
		if plateLines > 1 {
			plate = 64
		}
		if value := mediaRound(plate * scale); value > bottomW {
			bottomW = value
		}
	}
	pad := 0
	if options["shadow"] != false {
		pad = mediaRound(float64(frameW) * 0.95)
	}
	totalW := pad*2 + frameW*2 + mat*2 + innerW
	totalH := pad*2 + frameW + bottomW + mat*2 + innerH
	return totalW, totalH, nil
}

// 💡 dry-run / テストの決定的な記述子
func mediaDescriptor(name string,
	args []interface{}) (interface{}, error) {
	switch name {
	case "make_image":
		if len(args) < 1 {
			return nil, fmt.Errorf(
				"make_image には出力先のパスが必要です。")
		}
		options := mediaOptions(args, 1)
		width := int(toNumber(options["width"]))
		if width == 0 {
			width = 800
		}
		height := int(toNumber(options["height"]))
		if height == 0 {
			height = 450
		}
		if width < 16 || width > 4000 ||
			height < 16 || height > 4000 {
			return nil, fmt.Errorf(
				"画像の幅と高さは16〜4000にしてください。")
		}
		return mediaFileDescriptor(
			toText(args[0]), width, height, options), nil
	case "image_info":
		var source interface{}
		if len(args) > 0 {
			source = args[0]
		}
		width, height := mediaSourceDims(source)
		label := ""
		if record := obj(source); record != nil {
			label = toText(record["filename"])
			if label == "" {
				label = toText(record["path"])
			}
		} else {
			label = toText(source)
		}
		record := mediaFileDescriptor(
			label, width, height, map[string]interface{}{})
		extension := strings.TrimPrefix(strings.ToLower(
			filepath.Ext(toText(record.get("filename")))), ".")
		return newOrdered(
			"filename", record.get("filename"),
			"extension", extension, "format", extension,
			"size", float64(0),
			"width", float64(width), "height", float64(height),
			"content_type", record.get("content_type")), nil
	case "process_image":
		if len(args) < 2 {
			return nil, fmt.Errorf(
				"process_image には対象と出力先が必要です。")
		}
		options := mediaOptions(args, 2)
		width, height := mediaSourceDims(args[0])
		cropW := int(toNumber(options["crop_width"]))
		cropH := int(toNumber(options["crop_height"]))
		if cropW > 0 || cropH > 0 {
			if cropW > 0 {
				width = cropW
			} else {
				width -= int(toNumber(options["crop_x"]))
			}
			if cropH > 0 {
				height = cropH
			} else {
				height -= int(toNumber(options["crop_y"]))
			}
		}
		rotate := int(toNumber(options["rotate"])) % 360
		if rotate == 90 || rotate == 270 {
			width, height = height, width
		}
		targetW := int(toNumber(options["width"]))
		targetH := int(toNumber(options["height"]))
		if targetW > 0 || targetH > 0 {
			if targetW == 0 {
				targetW = 1
				if height > 0 {
					targetW = mediaRound(float64(width) *
						float64(targetH) / float64(height))
					if targetW < 1 {
						targetW = 1
					}
				}
			}
			if targetH == 0 {
				targetH = 1
				if width > 0 {
					targetH = mediaRound(float64(height) *
						float64(targetW) / float64(width))
					if targetH < 1 {
						targetH = 1
					}
				}
			}
			width, height = targetW, targetH
		}
		return mediaFileDescriptor(
			toText(args[1]), width, height, options), nil
	case "overlay_image":
		if len(args) < 3 {
			return nil, fmt.Errorf(
				"overlay_image には対象・重ね画像・出力先が必要です。")
		}
		options := mediaOptions(args, 3)
		width, height := mediaSourceDims(args[0])
		return mediaFileDescriptor(
			toText(args[2]), width, height, options), nil
	case "make_quote_image":
		if len(args) < 2 {
			return nil, fmt.Errorf(
				"make_quote_image にはアバターと出力先が必要です。")
		}
		options := mediaOptions(args, 2)
		return mediaFileDescriptor(
			toText(args[1]), 1200, 675, options), nil
	case "frame_image":
		if len(args) < 2 {
			return nil, fmt.Errorf(
				"frame_image には対象と出力先が必要です。")
		}
		options := mediaOptions(args, 2)
		innerW, innerH := mediaSourceDims(args[0])
		totalW, totalH, err := frameDims(innerW, innerH, options)
		if err != nil {
			return nil, err
		}
		return mediaFileDescriptor(
			toText(args[1]), totalW, totalH, options), nil
	}
	return nil, fmt.Errorf("%s に対応していません。", name)
}

// 💡 #RRGGBB を色にする
func mediaParseColor(text, fallback string) color.RGBA {
	if len(text) != 7 || text[0] != '#' {
		text = fallback
	}
	value, err := strconv.ParseUint(text[1:], 16, 32)
	if err != nil {
		value = 0x5865F2
	}
	return color.RGBA{
		R: uint8(value >> 16), G: uint8(value >> 8),
		B: uint8(value), A: 255}
}

// 💡 画像を読み込む（PNG / JPEG / GIF）
func mediaLoadImage(source interface{}) (image.Image, error) {
	raw := attachmentLabel(source)
	full, _, err := safeLocalPath(raw)
	if err != nil {
		return nil, err
	}
	file, err := os.Open(full)
	if err != nil {
		return nil, fmt.Errorf("ファイルが見つかりません: %s", raw)
	}
	defer file.Close()
	img, _, err := image.Decode(file)
	if err != nil {
		return nil, fmt.Errorf("画像ファイルが読めませんでした。")
	}
	return img, nil
}

// 💡 画像を出力先へ書く（拡張子で形式を選ぶ）
func mediaSaveImage(img image.Image, dest string,
	options map[string]interface{}) (*ordered, error) {
	full, clean, err := safeLocalPath(dest)
	if err != nil {
		return nil, err
	}
	if _, err := os.Stat(full); err == nil &&
		options["overwrite"] != true {
		return nil, fmt.Errorf(
			"%s はすでにあります。overwrite: true で"+
				"上書きできます。", dest)
	}
	if err := os.MkdirAll(filepath.Dir(full), 0o700); err != nil {
		return nil, err
	}
	file, err := os.Create(full)
	if err != nil {
		return nil, err
	}
	switch strings.ToLower(filepath.Ext(clean)) {
	case ".jpg", ".jpeg":
		err = jpeg.Encode(file, img, nil)
	case ".gif":
		err = gif.Encode(file, img, nil)
	default:
		err = png.Encode(file, img)
	}
	closeErr := file.Close()
	if err != nil {
		return nil, err
	}
	if closeErr != nil {
		return nil, closeErr
	}
	bounds := img.Bounds()
	record := mediaFileDescriptor(
		clean, bounds.Dx(), bounds.Dy(), options)
	record.set("id", clean)
	if info, err := os.Stat(full); err == nil {
		record.set("size", float64(info.Size()))
	}
	return record, nil
}

// 💡 最近傍で拡縮する
func mediaResize(src image.Image, width, height int) *image.RGBA {
	if width < 1 {
		width = 1
	}
	if height < 1 {
		height = 1
	}
	bounds := src.Bounds()
	out := image.NewRGBA(image.Rect(0, 0, width, height))
	for y := 0; y < height; y++ {
		sy := bounds.Min.Y + y*bounds.Dy()/height
		for x := 0; x < width; x++ {
			sx := bounds.Min.X + x*bounds.Dx()/width
			out.Set(x, y, src.At(sx, sy))
		}
	}
	return out
}

// 💡 実接続のメディア処理（作業ディレクトリ内の相対パスだけ）
func mediaLive(name string, args []interface{}) (interface{}, error) {
	switch name {
	case "make_image":
		if len(args) < 1 {
			return nil, fmt.Errorf(
				"make_image には出力先のパスが必要です。")
		}
		options := mediaOptions(args, 1)
		width := int(toNumber(options["width"]))
		if width == 0 {
			width = 800
		}
		height := int(toNumber(options["height"]))
		if height == 0 {
			height = 450
		}
		if width < 16 || width > 4000 ||
			height < 16 || height > 4000 {
			return nil, fmt.Errorf(
				"画像の幅と高さは16〜4000にしてください。")
		}
		base := mediaParseColor(
			toText(options["color"]), "#5865F2")
		accentText := toText(options["accent"])
		accent := color.RGBA{
			R: 255 - base.R/2, G: 255 - base.G/2,
			B: 255 - base.B/2, A: 255}
		if accentText != "" {
			accent = mediaParseColor(accentText, "#5865F2")
		}
		img := image.NewRGBA(image.Rect(0, 0, width, height))
		band := height / 8
		if band < 8 {
			band = 8
		}
		top := height / 40
		if top < 4 {
			top = 4
		}
		for y := 0; y < height; y++ {
			for x := 0; x < width; x++ {
				if y >= height-band || y < top {
					img.SetRGBA(x, y, accent)
				} else {
					img.SetRGBA(x, y, base)
				}
			}
		}
		return mediaSaveImage(img, toText(args[0]), options)
	case "image_info":
		var source interface{}
		if len(args) > 0 {
			source = args[0]
		}
		img, err := mediaLoadImage(source)
		if err != nil {
			// 💡 読めない対象は記述子の寸法で返す（media.py と同じく
			// 💡 寸法0もあり得る）
			return mediaDescriptor(name, args)
		}
		bounds := img.Bounds()
		label := attachmentLabel(source)
		record := mediaFileDescriptor(
			label, bounds.Dx(), bounds.Dy(),
			map[string]interface{}{})
		extension := strings.TrimPrefix(strings.ToLower(
			filepath.Ext(toText(record.get("filename")))), ".")
		size := float64(0)
		if full, _, err := safeLocalPath(label); err == nil {
			if info, err := os.Stat(full); err == nil {
				size = float64(info.Size())
			}
		}
		return newOrdered(
			"filename", record.get("filename"),
			"extension", extension, "format", extension,
			"size", size,
			"width", float64(bounds.Dx()),
			"height", float64(bounds.Dy()),
			"content_type", record.get("content_type")), nil
	case "process_image":
		if len(args) < 2 {
			return nil, fmt.Errorf(
				"process_image には対象と出力先が必要です。")
		}
		options := mediaOptions(args, 2)
		img, err := mediaLoadImage(args[0])
		if err != nil {
			return nil, err
		}
		bounds := img.Bounds()
		width, height := bounds.Dx(), bounds.Dy()
		cropX := int(toNumber(options["crop_x"]))
		cropY := int(toNumber(options["crop_y"]))
		cropW := int(toNumber(options["crop_width"]))
		cropH := int(toNumber(options["crop_height"]))
		if cropW > 0 || cropH > 0 {
			if cropW == 0 {
				cropW = width - cropX
			}
			if cropH == 0 {
				cropH = height - cropY
			}
			if cropX < 0 || cropY < 0 || cropW <= 0 ||
				cropH <= 0 || cropX+cropW > width ||
				cropY+cropH > height {
				return nil, fmt.Errorf(
					"切り抜き範囲が画像の外です。")
			}
			cropped := image.NewRGBA(
				image.Rect(0, 0, cropW, cropH))
			for y := 0; y < cropH; y++ {
				for x := 0; x < cropW; x++ {
					cropped.Set(x, y, img.At(
						bounds.Min.X+cropX+x,
						bounds.Min.Y+cropY+y))
				}
			}
			img = cropped
			width, height = cropW, cropH
			bounds = img.Bounds()
		}
		if options["grayscale"] == true {
			gray := image.NewRGBA(bounds)
			for y := 0; y < height; y++ {
				for x := 0; x < width; x++ {
					r, g, b, a := img.At(
						bounds.Min.X+x, bounds.Min.Y+y).RGBA()
					value := uint8((299*(r>>8) + 587*(g>>8) +
						114*(b>>8)) / 1000)
					gray.SetRGBA(x, y, color.RGBA{
						value, value, value, uint8(a >> 8)})
				}
			}
			img = gray
		}
		flip := toText(options["flip"])
		if flip == "horizontal" || flip == "vertical" {
			flipped := image.NewRGBA(
				image.Rect(0, 0, width, height))
			for y := 0; y < height; y++ {
				for x := 0; x < width; x++ {
					sx, sy := x, y
					if flip == "horizontal" {
						sx = width - 1 - x
					} else {
						sy = height - 1 - y
					}
					flipped.Set(x, y, img.At(
						bounds.Min.X+sx, bounds.Min.Y+sy))
				}
			}
			img = flipped
			bounds = img.Bounds()
		} else if flip != "" {
			return nil, fmt.Errorf(
				"flip は horizontal か vertical です。")
		}
		rotate := int(toNumber(options["rotate"])) % 360
		if rotate != 0 && rotate != 90 && rotate != 180 &&
			rotate != 270 {
			return nil, fmt.Errorf(
				"rotate は0、90、180、270のどれかです。")
		}
		for turn := 0; turn < rotate/90; turn++ {
			rotated := image.NewRGBA(
				image.Rect(0, 0, height, width))
			for y := 0; y < width; y++ {
				for x := 0; x < height; x++ {
					rotated.Set(x, y, img.At(
						bounds.Min.X+y,
						bounds.Min.Y+height-1-x))
				}
			}
			img = rotated
			width, height = height, width
			bounds = img.Bounds()
		}
		targetW := int(toNumber(options["width"]))
		targetH := int(toNumber(options["height"]))
		if targetW > 0 || targetH > 0 {
			if targetW == 0 {
				targetW = mediaRound(float64(width) *
					float64(targetH) / float64(height))
			}
			if targetH == 0 {
				targetH = mediaRound(float64(height) *
					float64(targetW) / float64(width))
			}
			img = mediaResize(img, targetW, targetH)
		}
		return mediaSaveImage(img, toText(args[1]), options)
	case "overlay_image":
		if len(args) < 3 {
			return nil, fmt.Errorf(
				"overlay_image には対象・重ね画像・出力先が必要です。")
		}
		options := mediaOptions(args, 3)
		base, err := mediaLoadImage(args[0])
		if err != nil {
			return nil, err
		}
		over, err := mediaLoadImage(args[1])
		if err != nil {
			return nil, err
		}
		targetW := int(toNumber(options["width"]))
		targetH := int(toNumber(options["height"]))
		if targetW > 0 || targetH > 0 {
			if targetW == 0 {
				targetW = base.Bounds().Dx()
			}
			if targetH == 0 {
				targetH = base.Bounds().Dy()
			}
			over = mediaResize(over, targetW, targetH)
		}
		bounds := base.Bounds()
		out := image.NewRGBA(
			image.Rect(0, 0, bounds.Dx(), bounds.Dy()))
		for y := 0; y < bounds.Dy(); y++ {
			for x := 0; x < bounds.Dx(); x++ {
				out.Set(x, y, base.At(
					bounds.Min.X+x, bounds.Min.Y+y))
			}
		}
		posX := int(toNumber(options["x"]))
		posY := int(toNumber(options["y"]))
		overBounds := over.Bounds()
		for y := 0; y < overBounds.Dy(); y++ {
			for x := 0; x < overBounds.Dx(); x++ {
				dx, dy := posX+x, posY+y
				if dx < 0 || dy < 0 || dx >= bounds.Dx() ||
					dy >= bounds.Dy() {
					continue
				}
				r, g, b, a := over.At(
					overBounds.Min.X+x,
					overBounds.Min.Y+y).RGBA()
				if a == 0 {
					continue
				}
				if a == 0xffff {
					out.Set(dx, dy, over.At(
						overBounds.Min.X+x,
						overBounds.Min.Y+y))
					continue
				}
				br, bg, bb, _ := out.At(dx, dy).RGBA()
				alpha := float64(a) / 0xffff
				out.SetRGBA(dx, dy, color.RGBA{
					uint8((float64(r>>8)*alpha +
						float64(br>>8)*(1-alpha))),
					uint8((float64(g>>8)*alpha +
						float64(bg>>8)*(1-alpha))),
					uint8((float64(b>>8)*alpha +
						float64(bb>>8)*(1-alpha))), 255})
			}
		}
		return mediaSaveImage(out, toText(args[2]), options)
	case "frame_image":
		if len(args) < 2 {
			return nil, fmt.Errorf(
				"frame_image には対象と出力先が必要です。")
		}
		options := mediaOptions(args, 2)
		img, err := mediaLoadImage(args[0])
		if err != nil {
			return nil, err
		}
		bounds := img.Bounds()
		innerW, innerH := bounds.Dx(), bounds.Dy()
		targetW := int(toNumber(options["width"]))
		if targetW > 0 && targetW != innerW {
			targetH := mediaRound(float64(innerH) *
				float64(targetW) / float64(innerW))
			img = mediaResize(img, targetW, targetH)
			innerW, innerH = targetW, targetH
			bounds = img.Bounds()
		}
		totalW, totalH, err := frameDims(innerW, innerH, options)
		if err != nil {
			return nil, err
		}
		palettes := map[string][3]color.RGBA{
			"gold":   {{146, 110, 32, 255}, {212, 175, 55, 255}, {250, 230, 150, 255}},
			"wood":   {{90, 60, 35, 255}, {139, 94, 60, 255}, {190, 145, 100, 255}},
			"black":  {{10, 10, 10, 255}, {35, 35, 35, 255}, {90, 90, 90, 255}},
			"white":  {{200, 200, 200, 255}, {245, 245, 245, 255}, {255, 255, 255, 255}},
			"silver": {{130, 135, 145, 255}, {192, 192, 192, 255}, {240, 242, 245, 255}},
		}
		style := strings.ToLower(toText(options["style"]))
		aliases := map[string]string{
			"金": "gold", "木": "wood", "黒": "black",
			"白": "white", "銀": "silver"}
		if alias, ok := aliases[style]; ok {
			style = alias
		}
		palette, ok := palettes[style]
		if !ok {
			palette = palettes["gold"]
		}
		out := image.NewRGBA(image.Rect(0, 0, totalW, totalH))
		offsetX := (totalW - innerW) / 2
		offsetY := (totalH - innerH) / 2
		for y := 0; y < totalH; y++ {
			for x := 0; x < totalW; x++ {
				if x >= offsetX && x < offsetX+innerW &&
					y >= offsetY && y < offsetY+innerH {
					out.Set(x, y, img.At(
						bounds.Min.X+x-offsetX,
						bounds.Min.Y+y-offsetY))
					continue
				}
				edge := x
				if y < edge {
					edge = y
				}
				if totalW-1-x < edge {
					edge = totalW - 1 - x
				}
				if totalH-1-y < edge {
					edge = totalH - 1 - y
				}
				switch {
				case edge < 3:
					out.SetRGBA(x, y, palette[0])
				case edge < offsetX-8:
					out.SetRGBA(x, y, palette[1])
				default:
					out.SetRGBA(x, y, palette[2])
				}
			}
		}
		return mediaSaveImage(out, toText(args[1]), options)
	}
	return nil, fmt.Errorf("%s に対応していません。", name)
}
