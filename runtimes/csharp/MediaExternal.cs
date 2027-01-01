// 📌 メディア組み込み（make_image等）と外部コマンド
// 💡 dry-runではPython参照実装と同じ決定的な記述子を返し、
// 💡 実接続ではBotフォルダ内のPNGを実際に生成・加工する。
// 💡 PNG以外の加工は明示エラーにする（黙って落とさない）
// 🔐 外部コマンドはbot宣言のexternal_commands許可リストだけを、
// 🔐 シェルなし・入出力上限・タイムアウト・最小環境変数で実行する
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.IO.Compression;
using System.Text;
using System.Threading;
using System.Threading.Tasks;

namespace SabaLang.CSharpRuntime;

internal sealed partial class Vm
{
    private static readonly HashSet<string> MediaBuiltins =
        new HashSet<string>
        {
            "make_image", "process_image", "overlay_image",
            "frame_image", "make_quote_image", "image_info",
        };

    private static readonly HashSet<string> ImageExtensions =
        new HashSet<string>
        {
            "png", "jpg", "jpeg", "gif", "webp", "bmp",
        };

    private const int MaxImagePixels = 16000000;

    internal static bool IsMediaBuiltin(string name)
    {
        return MediaBuiltins.Contains(name);
    }

    private static SabaException MediaError(string message, int line)
    {
        return new SabaException(
            message + "（" + line + "行目）", line);
    }

    private static Value MediaOptions(List<Value> args, int index)
    {
        Value value = ArgAt(args, index);
        return value.Kind == ValueKind.Record
            ? value
            : Value.NewRecord();
    }

    private static int MediaInt(Value? value, int fallback = 0)
    {
        if (value == null)
        {
            return fallback;
        }
        double number;
        if (value.Kind == ValueKind.Number)
        {
            number = value.Number;
        }
        else if (value.Kind == ValueKind.Bool)
        {
            number = value.Bool ? 1 : 0;
        }
        else if (value.Kind == ValueKind.Text &&
            double.TryParse(value.Text.Trim(),
                System.Globalization.NumberStyles.Float,
                System.Globalization.CultureInfo.InvariantCulture,
                out number))
        {
        }
        else
        {
            return fallback;
        }
        return double.IsFinite(number)
            ? (int)Math.Truncate(number)
            : fallback;
    }

    // 💡 Pythonのround（偶数丸め）にそろえる
    private static int MediaRound(double value)
    {
        double floor = Math.Floor(value);
        double diff = value - floor;
        if (diff > 0.5)
        {
            return (int)floor + 1;
        }
        if (diff < 0.5)
        {
            return (int)floor;
        }
        return (int)floor % 2 == 0 ? (int)floor : (int)floor + 1;
    }

    private static int[] MediaSourceDims(Value source)
    {
        string label;
        if (source.Kind == ValueKind.Record)
        {
            int width = MediaInt(source.Get("width"));
            int height = MediaInt(source.Get("height"));
            if (width != 0 && height != 0)
            {
                return new[] { width, height };
            }
            Value? filename = source.Get("filename");
            label = Util.Truthy(filename)
                ? Util.ToText(filename)
                : Util.ToText(source.Get("path"));
        }
        else
        {
            label = Util.ToText(source);
        }
        // 💡 偽Discordの合成PNGは64x64
        return label.EndsWith(".png",
                StringComparison.OrdinalIgnoreCase)
            ? new[] { 64, 64 }
            : new[] { 0, 0 };
    }

    private static string MediaExtension(string label)
    {
        string name = label.Replace('\\', '/');
        int slash = name.LastIndexOf('/');
        if (slash >= 0)
        {
            name = name.Substring(slash + 1);
        }
        int dot = name.LastIndexOf('.');
        return dot >= 0
            ? name.Substring(dot + 1).ToLowerInvariant()
            : "";
    }

    private static Value MediaDescriptorRecord(string path, int width,
        int height, Value options)
    {
        string trimmed = path.Replace('\\', '/').TrimEnd('/');
        string filename0 = trimmed;
        int slash = filename0.LastIndexOf('/');
        if (slash >= 0)
        {
            filename0 = filename0.Substring(slash + 1);
        }
        if (filename0.Length == 0)
        {
            filename0 = "file";
        }
        bool spoiler = Util.Truthy(options.Get("spoiler"));
        string filename = spoiler &&
            !filename0.StartsWith("SPOILER_",
                StringComparison.Ordinal)
            ? "SPOILER_" + filename0
            : filename0;
        string extension = MediaExtension(filename);
        string contentType = extension switch
        {
            "png" => "image/png",
            "jpg" => "image/jpeg",
            "jpeg" => "image/jpeg",
            "gif" => "image/gif",
            "webp" => "image/webp",
            "bmp" => "image/bmp",
            _ => "application/octet-stream",
        };
        return RecordOfPairs(
            "id", Value.FromText("dry-run-attachment"),
            "name", Value.FromText(filename),
            "filename", Value.FromText(filename),
            "url", Value.FromText(path),
            "size", Value.FromNumber(0),
            "spoiler", Value.FromBool(spoiler),
            "path", Value.FromText(path),
            "width", Value.FromNumber(width),
            "height", Value.FromNumber(height),
            "content_type", Value.FromText(contentType));
    }

    private sealed class FrameDims
    {
        public string Style = "gold";
        public int InnerW;
        public int InnerH;
        public int TotalW;
        public int TotalH;
    }

    // 💡 frame_imageの寸法計算（Python参照実装と同じ）
    private static FrameDims ComputeFrameDims(int innerW, int innerH,
        Value options, int line)
    {
        Value? styleValue = options.Get("style");
        string style = Util.Truthy(styleValue)
            ? Util.ToText(styleValue).ToLowerInvariant()
            : "gold";
        HashSet<string> styles = new HashSet<string>
        {
            "gold", "wood", "black", "white", "silver",
            "金", "木", "黒", "白", "銀",
        };
        if (!styles.Contains(style))
        {
            throw MediaError(
                "frame_image の style は gold（金）、wood（木）、" +
                "black（黒）、white（白）、silver（銀）の" +
                "どれかです。", line);
        }
        int width = innerW;
        int height = innerH;
        int targetW = MediaInt(options.Get("width"));
        if (targetW != 0 && width != 0 && targetW != width)
        {
            height = Math.Max(1,
                MediaRound((double)height * targetW / width));
            width = targetW;
        }
        int frameW = MediaInt(options.Get("frame_width"));
        if (frameW == 0)
        {
            frameW = Math.Max(20,
                Math.Min(76, MediaRound(width * 0.062)));
        }
        int mat = Math.Max(10, MediaRound(frameW * 0.55));
        double scale = Math.Max(0.5, width / 800.0);
        int plateLines = 0;
        if (Util.Truthy(options.Get("title")))
        {
            plateLines++;
        }
        if (Util.Truthy(options.Get("author")))
        {
            plateLines++;
        }
        int bottomW = frameW;
        if (plateLines > 0)
        {
            bottomW = Math.Max(frameW, MediaRound(
                (plateLines > 1 ? 64 : 52) * scale));
        }
        Value? shadowValue = options.Get("shadow");
        bool shadow = shadowValue == null ||
            shadowValue.Kind == ValueKind.Null ||
            Util.Truthy(shadowValue);
        int pad = shadow ? MediaRound(frameW * 0.95) : 0;
        return new FrameDims
        {
            Style = style,
            InnerW = width,
            InnerH = height,
            TotalW = pad * 2 + frameW * 2 + mat * 2 + width,
            TotalH = pad * 2 + frameW + bottomW + mat * 2 + height,
        };
    }

    // 💡 dry-runの決定的な記述子（Python参照実装と同じ）
    private Value MediaDescriptor(string name, List<Value> args,
        int line)
    {
        if (name == "make_image")
        {
            Value options = MediaOptions(args, 1);
            int width = MediaInt(options.Get("width"), 800);
            if (width == 0)
            {
                width = 800;
            }
            int height = MediaInt(options.Get("height"), 450);
            if (height == 0)
            {
                height = 450;
            }
            if (width < 16 || width > 4000 ||
                height < 16 || height > 4000)
            {
                throw MediaError(
                    "画像の幅と高さは16〜4000にしてください。", line);
            }
            return MediaDescriptorRecord(
                Util.ToText(ArgAt(args, 0)), width, height, options);
        }
        if (name == "image_info")
        {
            Value source = ArgAt(args, 0);
            int[] dims = MediaSourceDims(source);
            string label;
            if (source.Kind == ValueKind.Record)
            {
                Value? filename = source.Get("filename");
                label = Util.Truthy(filename)
                    ? Util.ToText(filename)
                    : Util.ToText(source.Get("path"));
            }
            else
            {
                label = Util.ToText(source);
            }
            Value record = MediaDescriptorRecord(label, dims[0],
                dims[1], Value.NewRecord());
            string infoFilename =
                Util.ToText(record.Get("filename"));
            string extension = MediaExtension(infoFilename);
            return RecordOfPairs(
                "filename", Value.FromText(infoFilename),
                "extension", Value.FromText(extension),
                "format", Value.FromText(extension),
                "size", Value.FromNumber(0),
                "width", Value.FromNumber(dims[0]),
                "height", Value.FromNumber(dims[1]),
                "content_type", record.Get("content_type") ??
                    Value.FromText("application/octet-stream"));
        }
        if (name == "process_image")
        {
            Value options = MediaOptions(args, 2);
            int[] dims = MediaSourceDims(ArgAt(args, 0));
            int width = dims[0];
            int height = dims[1];
            int cropW = MediaInt(options.Get("crop_width"));
            int cropH = MediaInt(options.Get("crop_height"));
            if (cropW != 0 || cropH != 0)
            {
                width = cropW != 0
                    ? cropW
                    : width - MediaInt(options.Get("crop_x"));
                height = cropH != 0
                    ? cropH
                    : height - MediaInt(options.Get("crop_y"));
            }
            int rotate = ((MediaInt(options.Get("rotate")) % 360) +
                360) % 360;
            if (rotate == 90 || rotate == 270)
            {
                (width, height) = (height, width);
            }
            int targetW = MediaInt(options.Get("width"));
            int targetH = MediaInt(options.Get("height"));
            if (targetW != 0 || targetH != 0)
            {
                if (targetW == 0)
                {
                    targetW = height != 0
                        ? Math.Max(1, MediaRound(
                            (double)width * targetH / height))
                        : 1;
                }
                if (targetH == 0)
                {
                    targetH = width != 0
                        ? Math.Max(1, MediaRound(
                            (double)height * targetW / width))
                        : 1;
                }
                width = targetW;
                height = targetH;
            }
            return MediaDescriptorRecord(
                Util.ToText(ArgAt(args, 1)), width, height, options);
        }
        if (name == "overlay_image")
        {
            Value options = MediaOptions(args, 3);
            int[] dims = MediaSourceDims(ArgAt(args, 0));
            return MediaDescriptorRecord(
                Util.ToText(ArgAt(args, 2)), dims[0], dims[1],
                options);
        }
        if (name == "make_quote_image")
        {
            Value quoteOptions = MediaOptions(args, 2);
            return MediaDescriptorRecord(
                Util.ToText(ArgAt(args, 1)), 1200, 675,
                quoteOptions);
        }
        // 💡 frame_image
        Value frameOptions = MediaOptions(args, 2);
        int[] inner = MediaSourceDims(ArgAt(args, 0));
        FrameDims frame = ComputeFrameDims(inner[0], inner[1],
            frameOptions, line);
        return MediaDescriptorRecord(
            Util.ToText(ArgAt(args, 1)), frame.TotalW, frame.TotalH,
            frameOptions);
    }

    private sealed class MediaPath
    {
        public string Full = "";
        public string Clean = "";
        public string Filename = "";
    }

    // 🔐 メディアのパスはBotフォルダ内の相対パスだけ許可する
    private MediaPath ResolveMediaPath(string label, int line)
    {
        string text = label;
        bool hasScheme = false;
        int colon = text.IndexOf(':');
        if (colon > 0)
        {
            hasScheme = true;
            for (int i = 0; i < colon; i++)
            {
                char c = text[i];
                bool ok = i == 0
                    ? char.IsLetter(c)
                    : char.IsLetterOrDigit(c) || c == '+' ||
                        c == '.' || c == '-';
                if (!ok)
                {
                    hasScheme = false;
                }
            }
        }
        if (text.Length == 0 || hasScheme ||
            text.StartsWith("/", StringComparison.Ordinal) ||
            text.StartsWith("\\", StringComparison.Ordinal))
        {
            throw MediaError(
                "メディアのパスはBotフォルダ内の相対パスで" +
                "指定してください。", line);
        }
        List<string> parts = new List<string>();
        foreach (string part in text.Replace('\\', '/').Split('/'))
        {
            if (part.Length > 0 && part != ".")
            {
                parts.Add(part);
            }
        }
        if (parts.Count == 0 || parts.Contains(".."))
        {
            throw MediaError(
                "メディアのパスはBotフォルダの外を指せません。",
                line);
        }
        string root = Path.GetFullPath(
            BaseDir ?? Directory.GetCurrentDirectory());
        string full = Path.GetFullPath(
            Path.Combine(root, string.Join(
                Path.DirectorySeparatorChar.ToString(), parts)));
        if (full != root &&
            !full.StartsWith(root + Path.DirectorySeparatorChar,
                StringComparison.Ordinal))
        {
            throw MediaError(
                "メディアのパスはBotフォルダの外を指せません。",
                line);
        }
        return new MediaPath
        {
            Full = full,
            Clean = string.Join("/", parts),
            Filename = parts[parts.Count - 1],
        };
    }

    private static string MediaSourceLabel(Value source)
    {
        if (source.Kind == ValueKind.Record)
        {
            foreach (string key in new[]
                { "path", "local_path", "filename", "name" })
            {
                Value? value = source.Get(key);
                if (Util.Truthy(value))
                {
                    return Util.ToText(value);
                }
            }
            return "";
        }
        return Util.ToText(source);
    }

    // 💡 #RRGGBBを色にする（不正なら既定色、Go実行系と同じ）
    private static byte[] MediaParseColor(Value? value, string fallback)
    {
        string text = Util.ToText(value);
        bool valid = text.Length == 7 && text[0] == '#';
        if (valid)
        {
            foreach (char c in text.Substring(1))
            {
                if (!Uri.IsHexDigit(c))
                {
                    valid = false;
                }
            }
        }
        if (!valid)
        {
            text = fallback;
        }
        int parsed = Convert.ToInt32(text.Substring(1), 16);
        return new byte[]
        {
            (byte)((parsed >> 16) & 255),
            (byte)((parsed >> 8) & 255),
            (byte)(parsed & 255),
            255,
        };
    }

    private sealed class MediaImage
    {
        public int Width;
        public int Height;
        public byte[] Pixels = Array.Empty<byte>();
    }

    // 💡 PNGのCRC32
    private static readonly uint[] CrcTable = BuildCrcTable();

    private static uint[] BuildCrcTable()
    {
        uint[] table = new uint[256];
        for (uint n = 0; n < 256; n++)
        {
            uint c = n;
            for (int k = 0; k < 8; k++)
            {
                c = (c & 1) != 0
                    ? 0xedb88320u ^ (c >> 1)
                    : c >> 1;
            }
            table[n] = c;
        }
        return table;
    }

    private static uint Crc32(byte[] data, int offset, int length)
    {
        uint crc = 0xffffffffu;
        for (int i = offset; i < offset + length; i++)
        {
            crc = (crc >> 8) ^ CrcTable[(crc ^ data[i]) & 255];
        }
        return crc ^ 0xffffffffu;
    }

    private static void WriteUInt32BE(Stream stream, uint value)
    {
        stream.WriteByte((byte)(value >> 24));
        stream.WriteByte((byte)(value >> 16));
        stream.WriteByte((byte)(value >> 8));
        stream.WriteByte((byte)value);
    }

    private static uint ReadUInt32BE(byte[] data, int offset)
    {
        return ((uint)data[offset] << 24) |
            ((uint)data[offset + 1] << 16) |
            ((uint)data[offset + 2] << 8) | data[offset + 3];
    }

    // 💡 RGBA画素列をPNGへ符号化する
    private static byte[] EncodePng(MediaImage image)
    {
        byte[] raw = new byte[
            image.Height * (1 + image.Width * 4)];
        for (int y = 0; y < image.Height; y++)
        {
            int rowStart = y * (1 + image.Width * 4);
            raw[rowStart] = 0;
            Array.Copy(image.Pixels, y * image.Width * 4,
                raw, rowStart + 1, image.Width * 4);
        }
        using MemoryStream output = new MemoryStream();
        output.Write(new byte[]
            { 137, 80, 78, 71, 13, 10, 26, 10 }, 0, 8);
        void Chunk(string kind, byte[] data)
        {
            WriteUInt32BE(output, (uint)data.Length);
            byte[] kindBytes = Encoding.ASCII.GetBytes(kind);
            output.Write(kindBytes, 0, 4);
            output.Write(data, 0, data.Length);
            byte[] crcData = new byte[4 + data.Length];
            Array.Copy(kindBytes, crcData, 4);
            Array.Copy(data, 0, crcData, 4, data.Length);
            WriteUInt32BE(output,
                Crc32(crcData, 0, crcData.Length));
        }
        byte[] header = new byte[13];
        header[0] = (byte)(image.Width >> 24);
        header[1] = (byte)(image.Width >> 16);
        header[2] = (byte)(image.Width >> 8);
        header[3] = (byte)image.Width;
        header[4] = (byte)(image.Height >> 24);
        header[5] = (byte)(image.Height >> 16);
        header[6] = (byte)(image.Height >> 8);
        header[7] = (byte)image.Height;
        header[8] = 8;
        header[9] = 6;
        Chunk("IHDR", header);
        using MemoryStream compressed = new MemoryStream();
        using (ZLibStream zlib = new ZLibStream(compressed,
            CompressionLevel.Optimal, true))
        {
            zlib.Write(raw, 0, raw.Length);
        }
        Chunk("IDAT", compressed.ToArray());
        Chunk("IEND", Array.Empty<byte>());
        return output.ToArray();
    }

    // 💡 8/16ビット・非インタレースPNGをRGBAへ復号する
    private static MediaImage DecodePng(byte[] data, int line)
    {
        byte[] signature = { 137, 80, 78, 71, 13, 10, 26, 10 };
        if (data.Length < 8)
        {
            throw MediaError("PNG ファイルではありません。", line);
        }
        for (int i = 0; i < 8; i++)
        {
            if (data[i] != signature[i])
            {
                throw MediaError("PNG ファイルではありません。", line);
            }
        }
        int pos = 8;
        int width = 0;
        int height = 0;
        int bitDepth = 0;
        int colorType = 0;
        List<byte[]> palette = new List<byte[]>();
        byte[] transparency = Array.Empty<byte>();
        using MemoryStream compressed = new MemoryStream();
        while (pos + 8 <= data.Length)
        {
            int length = (int)ReadUInt32BE(data, pos);
            if (length < 0 || pos + 12 + length > data.Length)
            {
                throw MediaError("PNG ファイルが壊れています。", line);
            }
            string kind = Encoding.ASCII.GetString(data, pos + 4, 4);
            int body = pos + 8;
            pos += 12 + length;
            if (kind == "IHDR")
            {
                width = (int)ReadUInt32BE(data, body);
                height = (int)ReadUInt32BE(data, body + 4);
                bitDepth = data[body + 8];
                colorType = data[body + 9];
                if (data[body + 12] != 0)
                {
                    throw MediaError(
                        "インタレースPNGは加工できません。" +
                        "別の画像を使ってください。", line);
                }
                if (bitDepth != 8 && bitDepth != 16)
                {
                    throw MediaError(
                        "このPNGは加工できません（ビット深度）。" +
                        "別の画像を使ってください。", line);
                }
            }
            else if (kind == "PLTE")
            {
                palette.Clear();
                for (int i = 0; i + 2 < length; i += 3)
                {
                    palette.Add(new byte[]
                    {
                        data[body + i], data[body + i + 1],
                        data[body + i + 2],
                    });
                }
            }
            else if (kind == "tRNS")
            {
                transparency = new byte[length];
                Array.Copy(data, body, transparency, 0, length);
            }
            else if (kind == "IDAT")
            {
                compressed.Write(data, body, length);
            }
            else if (kind == "IEND")
            {
                break;
            }
        }
        if (width <= 0 || height <= 0 ||
            (long)width * height > MaxImagePixels)
        {
            throw MediaError("画像の大きさが上限を超えています。",
                line);
        }
        int channels = colorType switch
        {
            0 => 1,
            2 => 3,
            3 => 1,
            4 => 2,
            6 => 4,
            _ => 0,
        };
        if (channels == 0)
        {
            throw MediaError("このPNGは加工できません（色形式）。",
                line);
        }
        int step = bitDepth == 16 ? 2 : 1;
        int stride = width * channels * step;
        long expected = (long)height * (1 + stride);
        byte[] raw;
        try
        {
            compressed.Position = 0;
            using ZLibStream zlib = new ZLibStream(compressed,
                CompressionMode.Decompress);
            using MemoryStream inflated = new MemoryStream();
            byte[] buffer = new byte[8192];
            int read;
            while ((read = zlib.Read(buffer, 0, buffer.Length)) > 0)
            {
                inflated.Write(buffer, 0, read);
                if (inflated.Length > expected)
                {
                    throw MediaError(
                        "画像の大きさが上限を超えています。", line);
                }
            }
            raw = inflated.ToArray();
        }
        catch (SabaException)
        {
            throw;
        }
        catch (Exception ex) when (
            ex is InvalidDataException || ex is IOException)
        {
            throw MediaError("PNG ファイルが壊れています。", line);
        }
        int bytesPerPixel = channels * step;
        byte[] pixels = new byte[width * height * 4];
        byte[] previous = new byte[stride];
        int offset = 0;
        for (int y = 0; y < height; y++)
        {
            if (offset + 1 + stride > raw.Length)
            {
                throw MediaError("PNG ファイルが壊れています。", line);
            }
            int filterKind = raw[offset];
            byte[] row = new byte[stride];
            Array.Copy(raw, offset + 1, row, 0, stride);
            offset += 1 + stride;
            for (int i = 0; i < stride; i++)
            {
                int left = i >= bytesPerPixel
                    ? row[i - bytesPerPixel]
                    : 0;
                int up = previous[i];
                int upLeft = i >= bytesPerPixel
                    ? previous[i - bytesPerPixel]
                    : 0;
                int predictor;
                if (filterKind == 0)
                {
                    predictor = 0;
                }
                else if (filterKind == 1)
                {
                    predictor = left;
                }
                else if (filterKind == 2)
                {
                    predictor = up;
                }
                else if (filterKind == 3)
                {
                    predictor = (left + up) / 2;
                }
                else if (filterKind == 4)
                {
                    int guess = left + up - upLeft;
                    int dLeft = Math.Abs(guess - left);
                    int dUp = Math.Abs(guess - up);
                    int dUpLeft = Math.Abs(guess - upLeft);
                    predictor = dLeft <= dUp && dLeft <= dUpLeft
                        ? left
                        : dUp <= dUpLeft ? up : upLeft;
                }
                else
                {
                    throw MediaError(
                        "PNG ファイルが壊れています。", line);
                }
                row[i] = (byte)((row[i] + predictor) & 255);
            }
            for (int x = 0; x < width; x++)
            {
                int baseIndex = x * channels * step;
                byte[] values = new byte[channels];
                for (int c = 0; c < channels; c++)
                {
                    values[c] = row[baseIndex + c * step];
                }
                int outIndex = (y * width + x) * 4;
                if (colorType == 0)
                {
                    pixels[outIndex] = values[0];
                    pixels[outIndex + 1] = values[0];
                    pixels[outIndex + 2] = values[0];
                    pixels[outIndex + 3] = 255;
                }
                else if (colorType == 2)
                {
                    pixels[outIndex] = values[0];
                    pixels[outIndex + 1] = values[1];
                    pixels[outIndex + 2] = values[2];
                    pixels[outIndex + 3] = 255;
                }
                else if (colorType == 3)
                {
                    byte[] rgb = values[0] < palette.Count
                        ? palette[values[0]]
                        : new byte[] { 0, 0, 0 };
                    pixels[outIndex] = rgb[0];
                    pixels[outIndex + 1] = rgb[1];
                    pixels[outIndex + 2] = rgb[2];
                    pixels[outIndex + 3] =
                        values[0] < transparency.Length
                            ? transparency[values[0]]
                            : (byte)255;
                }
                else if (colorType == 4)
                {
                    pixels[outIndex] = values[0];
                    pixels[outIndex + 1] = values[0];
                    pixels[outIndex + 2] = values[0];
                    pixels[outIndex + 3] = values[1];
                }
                else
                {
                    Array.Copy(values, 0, pixels, outIndex, 4);
                }
            }
            previous = row;
        }
        return new MediaImage
        {
            Width = width,
            Height = height,
            Pixels = pixels,
        };
    }

    // 💡 画像ヘッダから寸法だけ読む（image_info用）
    private static int[] ImageHeaderDims(byte[] data)
    {
        if (data.Length >= 24 &&
            Encoding.ASCII.GetString(data, 1, 3) == "PNG")
        {
            return new[]
            {
                (int)ReadUInt32BE(data, 16),
                (int)ReadUInt32BE(data, 20),
            };
        }
        if (data.Length >= 10)
        {
            string head = Encoding.ASCII.GetString(data, 0, 6);
            if (head == "GIF87a" || head == "GIF89a")
            {
                return new[]
                {
                    data[6] | (data[7] << 8),
                    data[8] | (data[9] << 8),
                };
            }
        }
        if (data.Length >= 26 && data[0] == 0x42 && data[1] == 0x4d)
        {
            return new[]
            {
                Math.Abs(BitConverter.ToInt32(data, 18)),
                Math.Abs(BitConverter.ToInt32(data, 22)),
            };
        }
        if (data.Length >= 4 && data[0] == 0xff && data[1] == 0xd8)
        {
            int pos = 2;
            while (pos + 9 < data.Length)
            {
                if (data[pos] != 0xff)
                {
                    break;
                }
                int marker = data[pos + 1];
                int length = (data[pos + 2] << 8) | data[pos + 3];
                if (marker == 0xc0 || marker == 0xc1 ||
                    marker == 0xc2)
                {
                    return new[]
                    {
                        (data[pos + 7] << 8) | data[pos + 8],
                        (data[pos + 5] << 8) | data[pos + 6],
                    };
                }
                if (length < 2)
                {
                    break;
                }
                pos += 2 + length;
            }
        }
        if (data.Length >= 30 &&
            Encoding.ASCII.GetString(data, 0, 4) == "RIFF" &&
            Encoding.ASCII.GetString(data, 8, 4) == "WEBP")
        {
            string kind = Encoding.ASCII.GetString(data, 12, 4);
            if (kind == "VP8X")
            {
                return new[]
                {
                    1 + (data[24] | (data[25] << 8) |
                        (data[26] << 16)),
                    1 + (data[27] | (data[28] << 8) |
                        (data[29] << 16)),
                };
            }
            if (kind == "VP8L" && data.Length >= 25)
            {
                uint bits = BitConverter.ToUInt32(data, 21);
                return new[]
                {
                    1 + (int)(bits & 0x3fff),
                    1 + (int)((bits >> 14) & 0x3fff),
                };
            }
            if (kind == "VP8 " && data.Length >= 30)
            {
                return new[]
                {
                    (data[26] | (data[27] << 8)) & 0x3fff,
                    (data[28] | (data[29] << 8)) & 0x3fff,
                };
            }
        }
        return new[] { 0, 0 };
    }

    private MediaImage MediaLoadPng(Value source, int line)
    {
        string label = MediaSourceLabel(source);
        string extension = MediaExtension(label);
        if (!ImageExtensions.Contains(extension))
        {
            throw MediaError("加工できるのは画像ファイルです。", line);
        }
        if (extension != "png")
        {
            throw MediaError(
                "この実行系ではPNG以外の画像加工はできません。" +
                "PNGに変換してから使ってください。", line);
        }
        MediaPath resolved = ResolveMediaPath(label, line);
        byte[] data;
        try
        {
            data = File.ReadAllBytes(resolved.Full);
        }
        catch (Exception ex) when (
            ex is IOException || ex is UnauthorizedAccessException)
        {
            throw MediaError(
                "ファイルが見つかりません: " + label, line);
        }
        return DecodePng(data, line);
    }

    private Value MediaSavePng(MediaImage image, string dest,
        Value options, int line)
    {
        string extension = MediaExtension(dest);
        if (!ImageExtensions.Contains(extension))
        {
            throw MediaError("出力先は画像ファイルにしてください。",
                line);
        }
        if (extension != "png")
        {
            throw MediaError(
                "この実行系ではPNG以外の画像出力はできません。" +
                "出力先を .png にしてください。", line);
        }
        MediaPath resolved = ResolveMediaPath(dest, line);
        if (File.Exists(resolved.Full) &&
            !Util.Truthy(options.Get("overwrite")))
        {
            throw MediaError(
                dest + " はすでにあります。overwrite: true で" +
                "上書きできます。", line);
        }
        string? directory = Path.GetDirectoryName(resolved.Full);
        if (directory != null)
        {
            Directory.CreateDirectory(directory);
        }
        byte[] data = EncodePng(image);
        File.WriteAllBytes(resolved.Full, data);
        Value record = MediaDescriptorRecord(resolved.Clean,
            image.Width, image.Height, options);
        record.Set("id", Value.FromText(resolved.Clean));
        record.Set("size", Value.FromNumber(data.Length));
        record.Set("local_path", Value.FromText(resolved.Clean));
        return record;
    }

    private static MediaImage MediaResize(MediaImage image, int width,
        int height)
    {
        byte[] pixels = new byte[width * height * 4];
        for (int y = 0; y < height; y++)
        {
            int sy = Math.Min(image.Height - 1,
                y * image.Height / height);
            for (int x = 0; x < width; x++)
            {
                int sx = Math.Min(image.Width - 1,
                    x * image.Width / width);
                Array.Copy(image.Pixels,
                    (sy * image.Width + sx) * 4,
                    pixels, (y * width + x) * 4, 4);
            }
        }
        return new MediaImage
        {
            Width = width,
            Height = height,
            Pixels = pixels,
        };
    }

    // 💡 実接続のメディア処理（Go実行系と同じ簡易描画）
    private Value MediaLive(string name, List<Value> args, int line)
    {
        if (name == "make_image")
        {
            if (args.Count == 0)
            {
                throw MediaError(
                    "make_image には出力先のパスが必要です。", line);
            }
            Value options = MediaOptions(args, 1);
            int width = MediaInt(options.Get("width"));
            if (width == 0)
            {
                width = 800;
            }
            int height = MediaInt(options.Get("height"));
            if (height == 0)
            {
                height = 450;
            }
            if (width < 16 || width > 4000 ||
                height < 16 || height > 4000)
            {
                throw MediaError(
                    "画像の幅と高さは16〜4000にしてください。", line);
            }
            if ((long)width * height > MaxImagePixels)
            {
                throw MediaError(
                    "画像の大きさが上限を超えています。", line);
            }
            byte[] baseColor = MediaParseColor(
                options.Get("color"), "#5865F2");
            Value? accentValue = options.Get("accent");
            byte[] accent = Util.Truthy(accentValue)
                ? MediaParseColor(accentValue, "#5865F2")
                : new byte[]
                {
                    (byte)(255 - baseColor[0] / 2),
                    (byte)(255 - baseColor[1] / 2),
                    (byte)(255 - baseColor[2] / 2),
                    255,
                };
            byte[] pixels = new byte[width * height * 4];
            int band = Math.Max(8, height / 8);
            int top = Math.Max(4, height / 40);
            for (int y = 0; y < height; y++)
            {
                byte[] color = y >= height - band || y < top
                    ? accent
                    : baseColor;
                for (int x = 0; x < width; x++)
                {
                    Array.Copy(color, 0, pixels,
                        (y * width + x) * 4, 4);
                }
            }
            return MediaSavePng(new MediaImage
            {
                Width = width,
                Height = height,
                Pixels = pixels,
            }, Util.ToText(args[0]), options, line);
        }
        if (name == "image_info")
        {
            Value source = ArgAt(args, 0);
            string label = MediaSourceLabel(source);
            try
            {
                MediaPath resolved = ResolveMediaPath(label, line);
                byte[] data = File.ReadAllBytes(resolved.Full);
                int[] dims = ImageHeaderDims(data);
                if (dims[0] == 0 || dims[1] == 0)
                {
                    return MediaDescriptor(name, args, line);
                }
                Value record = MediaDescriptorRecord(label, dims[0],
                    dims[1], Value.NewRecord());
                string filename =
                    Util.ToText(record.Get("filename"));
                string extension = MediaExtension(filename);
                return RecordOfPairs(
                    "filename", Value.FromText(filename),
                    "extension", Value.FromText(extension),
                    "format", Value.FromText(extension),
                    "size", Value.FromNumber(data.Length),
                    "width", Value.FromNumber(dims[0]),
                    "height", Value.FromNumber(dims[1]),
                    "content_type", record.Get("content_type") ??
                        Value.FromText(
                            "application/octet-stream"));
            }
            catch (SabaException ex) when (
                ex.Message.Contains("相対パス") ||
                ex.Message.Contains("外を指"))
            {
                throw;
            }
            catch (Exception ex) when (
                ex is IOException ||
                ex is UnauthorizedAccessException ||
                ex is SabaException)
            {
                // 💡 読めない対象は記述子の寸法で返す
                // 💡 （Go実行系と同じ）
                return MediaDescriptor(name, args, line);
            }
        }
        if (name == "process_image")
        {
            if (args.Count < 2)
            {
                throw MediaError(
                    "process_image には対象と出力先が必要です。",
                    line);
            }
            Value options = MediaOptions(args, 2);
            MediaImage image = MediaLoadPng(args[0], line);
            int width = image.Width;
            int height = image.Height;
            int cropX = MediaInt(options.Get("crop_x"));
            int cropY = MediaInt(options.Get("crop_y"));
            int cropW = MediaInt(options.Get("crop_width"));
            int cropH = MediaInt(options.Get("crop_height"));
            if (cropW != 0 || cropH != 0)
            {
                cropW = cropW != 0 ? cropW : width - cropX;
                cropH = cropH != 0 ? cropH : height - cropY;
                if (cropX < 0 || cropY < 0 || cropW <= 0 ||
                    cropH <= 0 || cropX + cropW > width ||
                    cropY + cropH > height)
                {
                    throw MediaError("切り抜き範囲が画像の外です。",
                        line);
                }
                byte[] pixels = new byte[cropW * cropH * 4];
                for (int y = 0; y < cropH; y++)
                {
                    Array.Copy(image.Pixels,
                        ((cropY + y) * width + cropX) * 4,
                        pixels, y * cropW * 4, cropW * 4);
                }
                image = new MediaImage
                {
                    Width = cropW,
                    Height = cropH,
                    Pixels = pixels,
                };
                width = cropW;
                height = cropH;
            }
            if (Util.Truthy(options.Get("grayscale")))
            {
                byte[] pixels = (byte[])image.Pixels.Clone();
                for (int i = 0; i < pixels.Length; i += 4)
                {
                    byte gray = (byte)((299 * pixels[i] +
                        587 * pixels[i + 1] +
                        114 * pixels[i + 2]) / 1000);
                    pixels[i] = gray;
                    pixels[i + 1] = gray;
                    pixels[i + 2] = gray;
                }
                image.Pixels = pixels;
            }
            string flip = Util.ToText(options.Get("flip"));
            if (flip == "horizontal" || flip == "vertical")
            {
                byte[] pixels = new byte[width * height * 4];
                for (int y = 0; y < height; y++)
                {
                    for (int x = 0; x < width; x++)
                    {
                        int sx = flip == "horizontal"
                            ? width - 1 - x
                            : x;
                        int sy = flip == "vertical"
                            ? height - 1 - y
                            : y;
                        Array.Copy(image.Pixels,
                            (sy * width + sx) * 4,
                            pixels, (y * width + x) * 4, 4);
                    }
                }
                image.Pixels = pixels;
            }
            else if (flip.Length > 0)
            {
                throw MediaError(
                    "flip は horizontal か vertical です。", line);
            }
            int rotate = ((MediaInt(options.Get("rotate")) % 360) +
                360) % 360;
            if (rotate != 0 && rotate != 90 && rotate != 180 &&
                rotate != 270)
            {
                throw MediaError(
                    "rotate は0、90、180、270のどれかです。", line);
            }
            for (int turn = 0; turn < rotate / 90; turn++)
            {
                byte[] pixels = new byte[width * height * 4];
                for (int y = 0; y < width; y++)
                {
                    for (int x = 0; x < height; x++)
                    {
                        Array.Copy(image.Pixels,
                            ((height - 1 - x) * width + y) * 4,
                            pixels, (y * height + x) * 4, 4);
                    }
                }
                image = new MediaImage
                {
                    Width = height,
                    Height = width,
                    Pixels = pixels,
                };
                (width, height) = (height, width);
            }
            int targetW = MediaInt(options.Get("width"));
            int targetH = MediaInt(options.Get("height"));
            if (targetW != 0 || targetH != 0)
            {
                if (targetW == 0)
                {
                    targetW = Math.Max(1, MediaRound(
                        (double)width * targetH / height));
                }
                if (targetH == 0)
                {
                    targetH = Math.Max(1, MediaRound(
                        (double)height * targetW / width));
                }
                if (targetW < 1 || targetW > 4000 ||
                    targetH < 1 || targetH > 4000)
                {
                    throw MediaError(
                        "画像の幅と高さは1〜4000にしてください。",
                        line);
                }
                image = MediaResize(image, targetW, targetH);
            }
            return MediaSavePng(image, Util.ToText(args[1]),
                options, line);
        }
        if (name == "overlay_image")
        {
            if (args.Count < 3)
            {
                throw MediaError(
                    "overlay_image には対象・重ね画像・出力先が" +
                    "必要です。", line);
            }
            Value options = MediaOptions(args, 3);
            MediaImage baseImage = MediaLoadPng(args[0], line);
            MediaImage over = MediaLoadPng(args[1], line);
            int targetW = MediaInt(options.Get("width"));
            int targetH = MediaInt(options.Get("height"));
            if (targetW != 0 || targetH != 0)
            {
                over = MediaResize(over,
                    targetW != 0 ? targetW : baseImage.Width,
                    targetH != 0 ? targetH : baseImage.Height);
            }
            byte[] pixels = (byte[])baseImage.Pixels.Clone();
            int posX = MediaInt(options.Get("x"));
            int posY = MediaInt(options.Get("y"));
            for (int y = 0; y < over.Height; y++)
            {
                for (int x = 0; x < over.Width; x++)
                {
                    int dx = posX + x;
                    int dy = posY + y;
                    if (dx < 0 || dy < 0 || dx >= baseImage.Width ||
                        dy >= baseImage.Height)
                    {
                        continue;
                    }
                    int src = (y * over.Width + x) * 4;
                    int alpha = over.Pixels[src + 3];
                    if (alpha == 0)
                    {
                        continue;
                    }
                    int dst = (dy * baseImage.Width + dx) * 4;
                    if (alpha == 255)
                    {
                        Array.Copy(over.Pixels, src, pixels, dst, 4);
                        continue;
                    }
                    double ratio = alpha / 255.0;
                    for (int c = 0; c < 3; c++)
                    {
                        pixels[dst + c] = (byte)(
                            over.Pixels[src + c] * ratio +
                            pixels[dst + c] * (1 - ratio));
                    }
                    pixels[dst + 3] = 255;
                }
            }
            return MediaSavePng(new MediaImage
            {
                Width = baseImage.Width,
                Height = baseImage.Height,
                Pixels = pixels,
            }, Util.ToText(args[2]), options, line);
        }
        // 💡 frame_image
        if (args.Count < 2)
        {
            throw MediaError(
                "frame_image には対象と出力先が必要です。", line);
        }
        Value frameOptions = MediaOptions(args, 2);
        MediaImage frameImage = MediaLoadPng(args[0], line);
        FrameDims frameDims = ComputeFrameDims(frameImage.Width,
            frameImage.Height, frameOptions, line);
        if (frameDims.InnerW != frameImage.Width ||
            frameDims.InnerH != frameImage.Height)
        {
            frameImage = MediaResize(frameImage, frameDims.InnerW,
                frameDims.InnerH);
        }
        Dictionary<string, byte[][]> palettes =
            new Dictionary<string, byte[][]>
            {
                ["gold"] = new[]
                {
                    new byte[] { 146, 110, 32, 255 },
                    new byte[] { 212, 175, 55, 255 },
                    new byte[] { 250, 230, 150, 255 },
                },
                ["wood"] = new[]
                {
                    new byte[] { 90, 60, 35, 255 },
                    new byte[] { 139, 94, 60, 255 },
                    new byte[] { 190, 145, 100, 255 },
                },
                ["black"] = new[]
                {
                    new byte[] { 10, 10, 10, 255 },
                    new byte[] { 35, 35, 35, 255 },
                    new byte[] { 90, 90, 90, 255 },
                },
                ["white"] = new[]
                {
                    new byte[] { 200, 200, 200, 255 },
                    new byte[] { 245, 245, 245, 255 },
                    new byte[] { 255, 255, 255, 255 },
                },
                ["silver"] = new[]
                {
                    new byte[] { 130, 135, 145, 255 },
                    new byte[] { 192, 192, 192, 255 },
                    new byte[] { 240, 242, 245, 255 },
                },
            };
        Dictionary<string, string> aliases =
            new Dictionary<string, string>
            {
                ["金"] = "gold",
                ["木"] = "wood",
                ["黒"] = "black",
                ["白"] = "white",
                ["銀"] = "silver",
            };
        string paletteName = aliases.TryGetValue(frameDims.Style,
            out string? alias)
            ? alias
            : frameDims.Style;
        byte[][] palette = palettes.TryGetValue(paletteName,
            out byte[][]? found)
            ? found
            : palettes["gold"];
        int totalW = frameDims.TotalW;
        int totalH = frameDims.TotalH;
        byte[] framePixels = new byte[totalW * totalH * 4];
        int offsetX = (totalW - frameDims.InnerW) / 2;
        int offsetY = (totalH - frameDims.InnerH) / 2;
        for (int y = 0; y < totalH; y++)
        {
            for (int x = 0; x < totalW; x++)
            {
                int outIndex = (y * totalW + x) * 4;
                if (x >= offsetX && x < offsetX + frameDims.InnerW &&
                    y >= offsetY && y < offsetY + frameDims.InnerH)
                {
                    Array.Copy(frameImage.Pixels,
                        ((y - offsetY) * frameDims.InnerW +
                            (x - offsetX)) * 4,
                        framePixels, outIndex, 4);
                    continue;
                }
                int edge = Math.Min(Math.Min(x, y),
                    Math.Min(totalW - 1 - x, totalH - 1 - y));
                byte[] color = edge < 3
                    ? palette[0]
                    : edge < offsetX - 8 ? palette[1] : palette[2];
                Array.Copy(color, 0, framePixels, outIndex, 4);
            }
        }
        return MediaSavePng(new MediaImage
        {
            Width = totalW,
            Height = totalH,
            Pixels = framePixels,
        }, Util.ToText(args[1]), frameOptions, line);
    }

    // 🔐 外部コマンド（run_external）の入口
    private Value RunExternalBuiltin(List<Value> args, int line)
    {
        string declName = Util.ToText(ArgAt(args, 0));
        Value? decl = null;
        foreach (Value entry in
            Util.ArrField(BotDecl, "external_commands"))
        {
            if (Util.StrField(entry, "name") == declName)
            {
                decl = entry;
                break;
            }
        }
        if (decl == null)
        {
            throw MediaError(
                "外部コマンド " + declName + " は bot 宣言の " +
                "external_commands で許可されていません。" +
                "明示opt-inが必要です。", line);
        }
        List<string> argv = new List<string>();
        if (args.Count > 1 && args[1].Kind != ValueKind.Null)
        {
            if (args[1].Kind != ValueKind.List)
            {
                throw MediaError(
                    "run_external の2番目は引数のリストに" +
                    "してください。", line);
            }
            if (args[1].Items.Count > 32)
            {
                throw MediaError(
                    "run_external の引数は32件までです。", line);
            }
            foreach (Value item in args[1].Items)
            {
                if (item.Kind != ValueKind.Text &&
                    item.Kind != ValueKind.Number)
                {
                    throw MediaError(
                        "run_external の引数は文字列か数値の" +
                        "リストにしてください。", line);
                }
                string text = Util.ToText(item);
                if (Util.RuneCount(text) > 4000 ||
                    text.Contains("\0"))
                {
                    throw MediaError(
                        "run_external の引数が長すぎるか、" +
                        "使えない文字が入っています。", line);
                }
                argv.Add(text);
            }
        }
        Value options = MediaOptions(args, 2);
        string inputText = Util.ToText(options.Get("input"));
        int maxInput = MediaInt(decl.Get("max_input_bytes"));
        if (maxInput == 0)
        {
            maxInput = 65536;
        }
        if (Encoding.UTF8.GetByteCount(inputText) > maxInput)
        {
            throw MediaError(
                "run_external の入力は" + maxInput +
                "バイト以内にしてください。", line);
        }
        if (Host == null || DryRun)
        {
            // 💡 偽Discordと同じくdry-run / テストでは実実行しない
            throw MediaError(
                "外部コマンド " + declName +
                " は dry-run / テストでは実行しません。" +
                "偽Discordの external_stubs へ結果を" +
                "用意してください。", line);
        }
        return RunExternalLive(decl, declName, argv, inputText,
            options, line);
    }

    private sealed class CappedOutput
    {
        public byte[] Data = Array.Empty<byte>();
        public bool Truncated;
    }

    private static async Task<CappedOutput> ReadCappedAsync(
        Stream stream, int maxOutput)
    {
        using MemoryStream kept = new MemoryStream();
        byte[] buffer = new byte[8192];
        bool truncated = false;
        int read;
        while ((read = await stream.ReadAsync(
                buffer, 0, buffer.Length)) > 0)
        {
            if (kept.Length < maxOutput)
            {
                int take = (int)Math.Min(read,
                    maxOutput - kept.Length);
                kept.Write(buffer, 0, take);
                if (take < read)
                {
                    truncated = true;
                }
            }
            else
            {
                truncated = true;
            }
        }
        return new CappedOutput
        {
            Data = kept.ToArray(),
            Truncated = truncated,
        };
    }

    // 🔐 宣言済み外部コマンドをシェルなし・最小環境で実行する
    private Value RunExternalLive(Value decl, string name,
        List<string> argv, string inputText, Value options, int line)
    {
        Value? timeoutValue = decl.Get("timeout_seconds");
        double timeout = timeoutValue != null &&
            timeoutValue.Kind == ValueKind.Number &&
            timeoutValue.Number != 0
            ? timeoutValue.Number
            : 10;
        Value? requestedValue = options.Get("timeout_seconds");
        if (requestedValue != null &&
            requestedValue.Kind == ValueKind.Number &&
            requestedValue.Number < timeout)
        {
            timeout = requestedValue.Number;
        }
        if (!(timeout > 0))
        {
            throw MediaError(
                "run_external の timeout が正しくありません。", line);
        }
        int maxOutput = MediaInt(decl.Get("max_output_bytes"));
        if (maxOutput == 0)
        {
            maxOutput = 65536;
        }
        ProcessStartInfo start = new ProcessStartInfo
        {
            FileName = Util.ToText(decl.Get("command")),
            UseShellExecute = false,
            RedirectStandardInput = true,
            RedirectStandardOutput = true,
            RedirectStandardError = true,
            CreateNoWindow = true,
        };
        foreach (string arg in argv)
        {
            start.ArgumentList.Add(arg);
        }
        start.Environment.Clear();
        foreach (string key in new[]
            {
                "PATH", "LANG", "LC_ALL", "TZ", "SYSTEMROOT",
                "WINDIR", "TEMP", "TMP",
            })
        {
            string? value = Environment.GetEnvironmentVariable(key);
            if (value != null)
            {
                start.Environment[key] = value;
            }
        }
        Process process;
        try
        {
            process = Process.Start(start) ??
                throw new InvalidOperationException("start failed");
        }
        catch (Exception ex) when (
            ex is System.ComponentModel.Win32Exception ||
            ex is InvalidOperationException ||
            ex is IOException)
        {
            bool missing = ex is
                System.ComponentModel.Win32Exception win32 &&
                win32.NativeErrorCode == 2;
            throw MediaError(missing
                ? "外部コマンド " + name +
                    " の実行ファイルが見つかりません。" +
                    "bot 宣言の command の場所を確認してください。"
                : "外部コマンド " + name +
                    " を実行できませんでした。", line);
        }
        using (process)
        {
            Task<CappedOutput> stdoutTask = ReadCappedAsync(
                process.StandardOutput.BaseStream, maxOutput);
            Task<CappedOutput> stderrTask = ReadCappedAsync(
                process.StandardError.BaseStream, maxOutput);
            try
            {
                byte[] input = Encoding.UTF8.GetBytes(inputText);
                process.StandardInput.BaseStream.Write(
                    input, 0, input.Length);
                process.StandardInput.Close();
            }
            catch (IOException)
            {
                // 💡 相手が先に終わった場合は出力をそのまま返す
            }
            int timeoutMs = Math.Max(1,
                (int)Math.Round(timeout * 1000));
            if (!process.WaitForExit(timeoutMs))
            {
                try
                {
                    process.Kill(true);
                }
                catch (Exception ex) when (
                    ex is InvalidOperationException ||
                    ex is System.ComponentModel.Win32Exception)
                {
                    // 💡 既に終わっている場合はそのまま伝える
                }
                throw MediaError(
                    "外部コマンド " + name +
                    " が時間内に終わりませんでした。", line);
            }
            CappedOutput stdout = stdoutTask.GetAwaiter()
                .GetResult();
            CappedOutput stderr = stderrTask.GetAwaiter()
                .GetResult();
            return RecordOfPairs(
                "exit_code", Value.FromNumber(process.ExitCode),
                "stdout", Value.FromText(
                    Encoding.UTF8.GetString(stdout.Data)),
                "stderr", Value.FromText(
                    Encoding.UTF8.GetString(stderr.Data)),
                "truncated", Value.FromBool(
                    stdout.Truncated || stderr.Truncated));
        }
    }
}
