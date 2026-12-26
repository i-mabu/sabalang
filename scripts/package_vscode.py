# 📌 VS Code拡張のVSIX作成
"""依存なしで `editors/vscode` をVSIXへまとめる。

マーケットプレイス公開は行わない。作ったVSIXは
`code --install-extension <ファイル>` で導入できる。
"""

import json
import zipfile
from pathlib import Path
from xml.sax.saxutils import escape

ROOT = Path(__file__).resolve().parent.parent
EXTENSION = ROOT / "editors" / "vscode"

# 📌 VSIXへ入れるファイル
FILES = (
    "package.json",
    "language-configuration.json",
    "syntaxes/sabalang.tmLanguage.json",
    "snippets/sabalang.json",
    "src/extension.js",
    "images/icon.png",
    "README.md",
    "CHANGELOG.md",
    "LICENSE",
)


# 📌 VSIXマニフェストを作る
def vsix_manifest(package: dict) -> str:
    """拡張の素性をVSIX形式のXMLで返す。"""
    name = escape(package["name"])
    publisher = escape(package["publisher"])
    version = escape(package["version"])
    display = escape(package["displayName"])
    description = escape(package["description"])
    engine = escape(package["engines"]["vscode"])
    return f"""<?xml version="1.0" encoding="utf-8"?>
<PackageManifest Version="2.0.0" xmlns="http://schemas.microsoft.com/developer/vsx-schema/2011">
  <Metadata>
    <Identity Language="en-US" Id="{name}" Version="{version}" Publisher="{publisher}"/>
    <DisplayName>{display}</DisplayName>
    <Description xml:space="preserve">{description}</Description>
    <Tags>sabalang,discord,bot,saba</Tags>
    <Categories>Programming Languages,Snippets,Formatters,Linters</Categories>
    <GalleryFlags>Public</GalleryFlags>
    <Properties>
      <Property Id="Microsoft.VisualStudio.Code.Engine" Value="{engine}"/>
      <Property Id="Microsoft.VisualStudio.Code.ExtensionDependencies" Value=""/>
      <Property Id="Microsoft.VisualStudio.Code.ExtensionPack" Value=""/>
      <Property Id="Microsoft.VisualStudio.Code.ExtensionKind" Value="workspace"/>
      <Property Id="Microsoft.VisualStudio.Code.LocalizedLanguages" Value=""/>
      <Property Id="Microsoft.VisualStudio.Code.EnabledApiProposals" Value=""/>
    </Properties>
    <Icon>extension/images/icon.png</Icon>
  </Metadata>
  <Installation>
    <InstallationTarget Id="Microsoft.VisualStudio.Code"/>
  </Installation>
  <Dependencies/>
  <Assets>
    <Asset Type="Microsoft.VisualStudio.Code.Manifest" Path="extension/package.json" Addressable="true"/>
    <Asset Type="Microsoft.VisualStudio.Services.Content.Details" Path="extension/README.md" Addressable="true"/>
    <Asset Type="Microsoft.VisualStudio.Services.Content.Changelog" Path="extension/CHANGELOG.md" Addressable="true"/>
    <Asset Type="Microsoft.VisualStudio.Services.Content.License" Path="extension/LICENSE" Addressable="true"/>
    <Asset Type="Microsoft.VisualStudio.Services.Icons.Default" Path="extension/images/icon.png" Addressable="true"/>
  </Assets>
</PackageManifest>
"""


# 📌 内容型の一覧を作る
def content_types() -> str:
    return """<?xml version="1.0" encoding="utf-8"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="json" ContentType="application/json"/>
  <Default Extension="js" ContentType="application/javascript"/>
  <Default Extension="md" ContentType="text/markdown"/>
  <Default Extension="png" ContentType="image/png"/>
  <Default Extension="vsixmanifest" ContentType="text/xml"/>
  <Override PartName="/extension/LICENSE" ContentType="text/plain"/>
</Types>
"""


# 📌 VSIXを作る
def build_vsix(out_dir: Path | None = None) -> Path:
    """VSIXを作って、その場所を返す。"""
    package = json.loads(
        (EXTENSION / "package.json").read_text(encoding="utf-8"))
    target_dir = out_dir or (ROOT / "dist")
    target_dir.mkdir(parents=True, exist_ok=True)
    target = target_dir / (
        f"sabalang-vscode-{package['version']}.vsix")
    with zipfile.ZipFile(target, "w", zipfile.ZIP_DEFLATED) as archive:
        archive.writestr("[Content_Types].xml", content_types())
        archive.writestr("extension.vsixmanifest",
                         vsix_manifest(package))
        for relative in FILES:
            source = EXTENSION / relative
            if not source.is_file():
                raise FileNotFoundError(
                    f"拡張のファイルが見つかりません: {relative}")
            archive.write(source, f"extension/{relative}")
    return target


# 📌 入口
def main() -> int:
    target = build_vsix()
    print(f"VSIXを作りました: {target}")
    print("導入: code --install-extension " + str(target))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
