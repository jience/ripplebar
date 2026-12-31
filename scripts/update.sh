#!/bin/bash
# Update a known per-user installation without replacing local customizations.
set -euo pipefail
cd "$(dirname "$0")/.."
dest="${XDG_DATA_HOME:-$HOME/.local/share}/gnome-shell/extensions/island@local"
case "${1:-}" in
    ""|--demo|--no-restart) ;;
    *) echo "usage: $0 [--demo|--no-restart]" >&2; exit 2 ;;
esac
if [[ -L "$dest" || ! -f "$dest/.island-user-install" || ! -x "$dest/island" || -L "$dest/island" ]]; then
    echo '未找到由 scripts/install.sh 安装的主程序，未修改任何文件。' >&2
    exit 1
fi
# Stage imports before the entry point. Only replace known released modules.
changed=()
for file in strings.tsv i18n.js weather.js cities.js desktop.js clock.js config.js appearance.js system.js banners.js displays.js search.js session.js guidance.js prefs.js metadata.json extension.js; do
    if [[ "$file" =~ ^((system|config|prefs|appearance|clock|i18n|desktop|weather|cities|displays|search|session|guidance)\.js|strings\.tsv)$ && ! -e "$dest/$file" && ! -L "$dest/$file" ]]; then
        changed+=("$file")
        continue
    fi
    if [[ -f "$dest/$file" && ! -L "$dest/$file" ]]; then
        if cmp -s "extension/$file" "$dest/$file"; then continue; fi
        case "$file:$(sha256sum < "$dest/$file" | cut -d' ' -f1)" in
            metadata.json:b2f07d9fe1fc051def18d96fbee3b13c8d4da5f4080cbae083a1e26c4e32ea4c|\
            clock.js:a2355cce188760dae16e21ac6705aacaf0be367037c8ca9f74d258944939a53c|\
            config.js:25b7981aab8b5134dcda902fc39284784ce1e6fc65748d3b9726dc86f107ae2e|\
            displays.js:50fb2480a6943e8428422b101d0919827afc06f28f813646e3e32913ff508c66|\
            extension.js:012dc13dab5408c4f02f54f7df11a5823461b0e968c75deed639e64f4ff69ab8|\
            prefs.js:d9c19736346155bebf69aa6df87e0ca554cb6b1f479c4b2032b474264c7dcdb5|\
            strings.tsv:9c970841a024fd104934de93ab4e1ec22afe5182a62cf81d277e1ef1454fd1de|\
            config.js:b521dd4bf2439739e1c28139383c1d5d11084790d99ebb0df4b6348e0fefe778|\
            prefs.js:2bf9259db063bfa83bb05d6e2966df8f524c0b67a3051272589c41a70820fde0|\
            strings.tsv:983d3f00d7f03e1e993aa0fbbf8ea2ff5ded3a49d8b98887bc4bfb2527ee48a8|\
            appearance.js:7781949b0b827895917dce0dec703990c256ba6903386aa2a28c5c6d5651da01|\
            config.js:e39afef10d35df3797b46cf44e702e229d8f27ebaf1754cf91091c1183dae838|\
            extension.js:2bc0af7f9fd2df6dcb9f7e2e3d509f7d05611c190ce24100772b1ba0400c8770|\
            prefs.js:ea3e9b1d66f139b4a33cab6d6e83e71de3b31d976b3c87975d53161f86404e03|\
            strings.tsv:b3c1d7b0adf695f9fcca73965675932a98cab9e6b95c40dae0ef96236724fb91|\
            appearance.js:18f1255b0f5e936e29e3b4d8db274479c280f7fbb4fadd477a9daaf55037f19d|\
            strings.tsv:2cd7ded451e4363379020d8ec84cfbc69ffc16393a72e6fe982a88467f8f09b8|\
            appearance.js:6f96e497aab8ca8795a49e928296b8701dff938704f0d7cd2fb5fecf14419db4|\
            config.js:923b09aab8e9e1db458ecbf2ee95c5cfbae24152f09ad11c3d7881da56848d2e|\
            prefs.js:37c4b9136b4b12820d4a151a1c99fb7030ab477633e44f685f8b9c402d40c061|\
            strings.tsv:b250fb8d1afc2e47103a2dbed37c3ffca3ce8ecf8fdd1074b3839931dbadc4c6|\
            metadata.json:dd6945c26ca187a4a9bb25d99001e1aff0937f678feb8ecd8cf8a32ac229b2ba|\
            appearance.js:fc468beec1c2a60af7e6b511813145a9f3070955f0e7f0a0bc3d319e9520a6d7|\
            config.js:66c5ebf261f59cbc52ebb7f293e3950a477749cbd101e17dfd600342285a5980|\
            strings.tsv:a05654dd61e98c2ecc61249179e33689be45cb16065d9d4e89ac1c2ba58eb65a|\
            metadata.json:33ecfe240dcc24f0fca115eeebd7f4ed2c2dc04fff9117f8f9816fdb1534abb9|\
            appearance.js:baa9ddabda85252866bbe2e3636636ca6d5805a75159a39d04487cbc7c0cda05|\
            banners.js:e0d9b887503a983f872c5776b0b83e45c016205b45e0ed3ae382f12d23929127|\
            config.js:dfe629ac6713bd8c6b5e478963284de29341c4ead35c6d5dc639f11ab6723ebc|\
            extension.js:daa79db05374974f928126e0c9c1ba0363ce2fd0bb6d46b613f413060361d250|\
            strings.tsv:f2e04b0e61d4376eaae7accf793af3d7e934a089dcd85ad3220992f6d0b793e0|\
            metadata.json:e2d0aab6d50112f58131a59e418384f546f5b19147f463dd54afebb3ce0ceb48|\
            appearance.js:c7261668a7b0afdd32ceefb320cd24c9c28187c49210abfaf1431b1104cbd2d0|\
            cities.js:902df690e942d5b8e86ddc2101990248e0961e1eec8aaa3fa079dab3a816e5c3|\
            clock.js:b7e88e263dc09ea5966bd8e6ad8ee64183acf110459ea520621002513207c0ef|\
            config.js:f3a5f222c892bbdd64da85e21931254233430db3b9b7b8c2de5c64b070bd9bf1|\
            desktop.js:4eb93aea96ce20e30af8f715d840b4c1187120a44647c45f3ce5f3d41f6bda3f|\
            extension.js:455c29aa7cb44c574f43bcc38a00a22fb3b44a6a0d267da33931ecdd747fe2ec|\
            prefs.js:54d6d4b4ea6d63644c98a6cf1fb2627ff6be267b1ebebce08faf79995f41a9a1|\
            strings.tsv:b659e7fc4f83267e2915d9f3b9065dc24242aa2dbb1e01177875b30b78a7c810|\
            weather.js:82237bdde79b0bc24acec3793bba686004a6ce2fe9e76887a738451cff3dbafb|\
            metadata.json:7f0c5b807f2488d497aa7e62440bcc6aa605399f892417c594ebd3a073091870|\
            appearance.js:9e8c80b0ee81f644cb65b491691cd229209e2d89c00e0e5553fcbc2cfe94f4a4|\
            config.js:d3d422b797b51c300785e38abf2ef57afd12698e40b9fa921974694c1a6aa8f1|\
            extension.js:9b2ecebd7f428cdbc3066ed0cf9a13a5b68a192671e9f64a73e66e4d7e2af2f2|\
            prefs.js:625fac8c4e38ddef0dcb9b93bcc5badb2f37e546246a1d645b3f01d764344c6a|\
            strings.tsv:09c8350f11a806103da29cdc1f6c1639cd78b0d605c6776879b145fc33120df6|\
            weather.js:caac8a4d927ca8c9b7b71c552f359e56ea8203d68c081d8b7379c42ef14c4cc5|\
            extension.js:24c70bfaa182ee476071380169e7ee1af5bb95d155f6eef21ba6f6f8c8f91010|\
            config.js:ed97b07dbbf3e76ac215385bfe520ea0e119328dfaf745ad626ffd10f33fa417|\
            extension.js:61dff4d3716e7b9b8c178deb1e88f8221fe34dec11a46c8c18ff62310682b9be|\
            prefs.js:a168e26000192f25175ce8e9ce515d12915d68b3272d6b49979827d3fe39fc2e|\
            strings.tsv:6aee13c9703856e9f8c992fd548caa20a85c8c8839bd2e91ae49e8ea7af22b9a|\
            metadata.json:9b5cca350a71d19bce866bf8baa92564c5c8bd589ef5a57c555d2c2fc8d9c6f6|\
            appearance.js:a326c9be7884cef17d32523300ac4d6c51acd04c0ac02ea16d4209f321f1cf3d|\
            clock.js:87d2e8159213f2b60c485dc39d11df2211eff3e6be6d26455f321338b4a933a6|\
            config.js:e2c635047b89a365abdefc044811cd511fc3362a774b92e53d385428e9c01d68|\
            desktop.js:f21210429a948006b3b71812a43a01621a87bd95f2a549b03489af6a4222de1a|\
            extension.js:9a9962e22781a8e208fa844be9faeae6d1caa524e65becff1d1e57b67467dac9|\
            prefs.js:11ca6265a0153dc6b629a65e7441217811e5192c4e28fb3e9d985fdfad2807c0|\
            strings.tsv:17b672a2ac43bd588bbfd1bd186122e690387b52b8ac3d3e320519bf9d0e7c80|\
            appearance.js:25b182cd54263c921fbf882e220f57995456671268820c8730125fbf9f8e350e|\
            appearance.js:f0f8d7afab1dd65ca0a872b00b14d2510fbcf5e79dca09d4a8f7e262e99755d2|\
            banners.js:4c560e28c10946ac8b3dfc1da4a8c0f62088cd49ce215419b9afdcdbafb96a13|\
            clock.js:67e28e754853630ec8b21e36e35f030d7c48e99c90d885c3c5e181eda502439f|\
            config.js:b92bd27dfc64f409ff60717e47cc7957d449d732f0c8f118439a4c509510a892|\
            desktop.js:78e3b7c86f8845db71ab58e8260f92dae48e6fe47ad992aaae5b159b91749d41|\
            extension.js:c4d98b3194e3ab1c8f56526b31bebb76ed6b1a15c85f46a9b19b7bc994882055|\
            extension.js:fc79d01e261e3b178a0e7d29e1e87f219f569cce1d1d75914dc2651110f252a9|\
            metadata.json:cc04bce3ea176c4944e95d5f39c9586004249955c9e4abb48c12eb27f6f9d3d6|\
            prefs.js:f4b7836a80d8d835b65a7154534dc03757cace3b1ade14cf5b7330d10775e6a3|\
            strings.tsv:da99f37a9ffd6cac857e9615bf93441898ba0b5b21794db50af4fad39ad6e92a|\
            config.js:f5d550538af1bd31a21d2be71e7c1466561fc6b32eed3d3aafbbd9bd4fbade99|\
            extension.js:2d950e0301199e14507758a9e9d0ea3a687bcfa29a1876f78cba2aab9663eca3|\
            clock.js:a737d7bf3b437040d18d167450355f25a0ed3569283d5ae9a1f511eb7e6d5070|\
            metadata.json:cf367bb0ef855931251884f77c864ae7960e8f84b1613e4060a53ca6a3a3ed97|\
            prefs.js:e4d051d46d1c7238e813b7870ce6ab67bb0bde4efb48e06ac8c4cb44d8373147|\
            strings.tsv:1448be681be8c3ffc8f722f11a40960e1fca92477bfa94a0b9b909480d97d615|\
            extension.js:fb2f8cbca77ae3c7c9c137bc483e7179cec4af59e57de8103ec9f5e27f06c655|\
            config.js:f5b758b528cb7cf769b4a942d68bedc6f20886a2efc62ef8eaab229c9de50c0b|\
            prefs.js:07f9c182e4c82efb5c273c6017c2013078e23588a7e3629525cabacb471a8591|\
            strings.tsv:020ed5a23c00ac19ae8cde304a032947538b195812b2baab7d361341ee4c4270|\
            metadata.json:c7f2e7d5383f66c607a59a0ba14dfe993c5d4229e2fe494d1df37b15995b50b5|\
            extension.js:1c9d849e5e82783ce19d4a089220b01c5c48efe655b4f009d36cafd5f240f4f7|\
            config.js:32538029c7eb9538cd932d23b55678e531ba92b96089336a030eda446b3ecf2f|\
            prefs.js:61da83494402fbce7dd8a725087cdf1b20f163df67f5ccc018be212b405d8335|\
            strings.tsv:2fafe7585c20c4c0857eb5594f88d0fcb7bc1d5ff0a32d123886b891facaea68|\
            metadata.json:acd6ee9c403962f59399158856aed6aed5ba365ec48a097190455b19c527647c|\
            extension.js:320d0decabcf7a2b88efa2cf520543f97252a39c48e06d70b4513ba5e1ecf11a|\
            clock.js:2f229d6c992604ee1dd643bfaa0000a5a8c18318d1b4c9feb949b4273499f463|\
            config.js:7f2bfe8ed7c501d30221db27c4ee21a82b7a752c86f8df3c14469d56ccc111ee|\
            prefs.js:d9a494e2482a65100db77263673bff0bd25fcaf8f38ccf34f0e3be31665c3c54|\
            strings.tsv:51049859ff7665737b3310645d9cc68520c373442e899939a97082a32d9f892d|\
            prefs.js:a3abbc1bc1cf222df8164e2789fe022e23b3c09a502f3f48254bfd532ed57080|\
            strings.tsv:938942a57567a86168906cab9ae82e36102eb0ae41f24d50002cf6cc1be8da3f|\
            banners.js:1da7e9858c19450d1479e192ffbe53aeb40f69ba25e6f1798236ae841f8d837b|\
            clock.js:4aca3031e3618e4064a6b459c74195fc01b0185c31352071c514ab5d11041968|\
            config.js:35f5e8fbae3a589837d02674d4126eb05c37d234baa161da19c5a596678aad72|\
            extension.js:7d2b321a2afb24647003061d28ab69fadc87c5569d938e8f0d5468fd4c025127|\
            metadata.json:bb93f3d3a34c6fa2a6ff83879e9ce2cadfe2fa5beb521d1f4ce3380fe6261726|\
            prefs.js:0afde5ebc7ee1eee81301958a7eecc91d00290da3399699279d574682069a0cf|\
            strings.tsv:b9be268c54c436d77fb045b9ab9a34f90ad1b4bd27a5c223dfefdad7983b9410|\
            config.js:b155edff9ecc327d86f90536b426805cd0b112ec15259aa82f85b0307ac5a2d9|\
            prefs.js:31c5d2e2f4d59af9167238bb0a53b032f7062eb8a85e90e4205d4400d90a2bbb|\
            clock.js:d898250d5747fa77859a4b75c3656e9e3187d70a6b033f42f04ee5a5c05acc64|\
            banners.js:5998499acfa3e16130ef7a903d2dbeb6cca51110902332a18adc0b259d75ad3e|\
            extension.js:1df63bcd2705e9bfdf6703cb9a1b80b8e389b10dd58dc2ccae8eaa5ac65b115e|\
            metadata.json:1fbd84774c17753fc67a1b6dcf850042ad641f17f406b22ce2298eeb48f375b9|\
            metadata.json:43448d085a5a6892b2cd4efc4af3fe6659d5cd594a20962dc8d0689cfa755efd|\
            extension.js:2cab81f50491cdb245e67dca5997ae30f912f2ae6d71579616d19bd9deaea4ce|\
            config.js:4571cf535cc02b3474f532538b83e78578b81d202df2220ee9ccf372d353f28e|\
            prefs.js:984988a271bcf8e18cab2194be38e230401d0975d35a2d97ff7f469dbeb4813b|\
            metadata.json:eb815a48844a7a83b26df4edacfdb66d3746dae67edef37fe9160603adf96999|\
            extension.js:3e9c431b33a79f8c82f048ffda9d88e09d51975bf029b32e333d9b8aa70e868c|\
            extension.js:4db68d142824c0df19b309e0311969733864b3fba66b0fd365044b19c33f6461|\
            system.js:da2425ae7eaa2cda4152c1523a02233ae4b72b78c49e56e60104541591d1bf3a|\
            metadata.json:a4f0dcfa211cb27bbf757c8bf1f20688947aa1db624502c795a7fcabced0224d|\
            banners.js:70fe7d4b7fedaf3a18f7c202bf9064a86b35c06e369ca6f7b0389b188a1775cb|\
            banners.js:da6bd08e552a47f4997e23ff6ee7014a5fd7239501f9622128bdde63e5858500)
                changed+=("$file")
                continue ;;
        esac
    fi
    echo "发现未知或已编辑的 $file，已保留现有安装。" >&2
    exit 1
done
if [[ -L "$dest/island-usage" || ( -e "$dest/island-usage" && ! -f "$dest/island-usage" ) ]]; then
    echo "发现异常的 island-usage 路径，已保留现有安装。" >&2
    exit 1
fi
if [[ -f "$dest/island-usage" ]] && ! cmp -s scripts/island-usage "$dest/island-usage"; then
    case "$(sha256sum < "$dest/island-usage" | cut -d' ' -f1)" in
        5f84519c7d33f5eb40ae7495048db85df8acf6fdd0d8c0f51f3c43ba93c48af1|\
        e495f8a432b6fbf747ae25817860a972a33d4717157fbed50b79575b5fd88b29|\
        ac9a572e7ad8122b9bbb5e3ce1a32877fcd1fa368985bd143d3e48b969335946|\
        6b3ad7a08676338ad88d7173db9e75863db644ea3ca2a41ff7f3453286ac8c92|\
        8835f6045f686944a6a9e9e924b0f4d95df9557e373cd73c1d2d4aff590dff4f|\
        522447f71fe324bc656aa8ea63af9c158237918f8187500c75d28f543950eba1|\
        0379dd87506ea5b33eafa3519dc5e7a612ba567bf44a21dd259a4b3c2919b4c2|\
        f10fc7289a248ae2daffa401d4acbf36b54c0be840b110d9b45647d38820373a|\
        71961e5fc48a1c109038468b90e504899bc3996b5ea4f74115faea35f5822134|\
        8a08bf2e7548beaa0cc5bfb2b696be735bbf229720d1c8b1e016f25ac04f20be|\
        483c6367380e994fc476149508881501e9f1b7bb3908a298ec2a76cc81a109e8|\
        3c8038201f2f4e21aa4e57bf658b93261309c7ffd59362ea91ccb91bf2571ef8) ;;
        *) echo "发现未知或已编辑的 island-usage，已保留现有安装。" >&2
           exit 1 ;;
    esac
fi
cargo build --locked --offline --release
stage=$(mktemp -d "$dest/.update.XXXXXXXX")
trap 'rm -rf -- "$stage"' EXIT
install -m 755 target/release/island "$stage/island"
if (( ${#changed[@]} )) || ! cmp -s "$dest/island" "$stage/island" || [[ ! -x "$dest/island-usage" ]] || ! cmp -s "$dest/island-usage" scripts/island-usage; then
    backup=$(mktemp -d "$PWD/target/island-backup.XXXXXXXX")
    cp -p "$dest"/{island,extension.js,banners.js,metadata.json} "$backup/"
    for file in system.js desktop.js weather.js cities.js displays.js search.js session.js guidance.js config.js appearance.js prefs.js clock.js i18n.js strings.tsv island-usage; do
        if [[ -e "$dest/$file" ]]; then cp -p "$dest/$file" "$backup/"; fi
    done
    echo "旧版已备份到 $backup"
    install -m 755 scripts/island-usage "$stage/"
    mv -T "$stage/island-usage" "$dest/island-usage"
    for file in "${changed[@]}"; do install -m 644 "extension/$file" "$stage/$file"; done
    for file in "${changed[@]}"; do mv -T "$stage/$file" "$dest/$file"; done
    mv -T "$stage/island" "$dest/island"
fi
if (( ${#changed[@]} )); then
    echo '灵动岛扩展已更新。请保存工作，注销并重新登录 GNOME Wayland 以加载新模块。'
    exit 0
fi
if [[ "${1:-}" == --no-restart ]]; then exit 0; fi

has_owner() {
    gdbus call --session --dest org.freedesktop.DBus --object-path /org/freedesktop/DBus \
        --method org.freedesktop.DBus.NameHasOwner io.github.island.Notch | grep -q true
}
gnome-extensions disable island@local
for ((i=0; i<50; i++)); do
    if ! has_owner; then break; fi
    sleep 0.1
done
gnome-extensions enable island@local
if ! gdbus wait --session --timeout 8 io.github.island.Notch; then
    echo '未检测到主程序，请检查扩展状态。' >&2
    /usr/bin/python3 scripts/doctor.py
    exit 1
fi
if [[ "${1:-}" == --demo ]]; then
    "$dest/island" --demo
    echo '已请求在主屏演示。在项目目录运行 target/release/island --end-demo 退出。'
fi
