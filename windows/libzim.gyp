# Reemplaza el binding.gyp de @openzim/libzim, que solo contempla macOS y Linux.
{
  "targets": [{
    "target_name": "zim_binding",
    "sources": ["src/module.cc"],
    "include_dirs": [
      "<!@(node -p \"require('node-addon-api').include\")",
      "<(module_root_dir)/download/include",
    ],
    "defines": ["NAPI_CPP_EXCEPTIONS", "NOMINMAX"],
    "libraries": ["<(module_root_dir)/download/lib/zim.lib"],
    "configurations": {
      "Release": {
        "msvs_settings": {
          "VCCLCompilerTool": {
            # /MD: comparte la memoria con zim-9.dll. Con el valor de Node (/MT) cada lado
            # liberaría textos que reservó el otro.
            "RuntimeLibrary": 2,
            "ExceptionHandling": 1,
            "AdditionalOptions": ["/std:c++20", "/utf-8"],
          },
        },
      },
    },
  }],
}
