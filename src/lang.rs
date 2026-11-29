//! Language-specific data: keywords, types, intrinsics, docs and live templates.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    Glsl,
    Hlsl,
    Wgsl,
}

impl Lang {
    pub fn from_id(id: &str) -> Self {
        match id {
            "hlsl" => Self::Hlsl,
            "wgsl" => Self::Wgsl,
            _ => Self::Glsl,
        }
    }

    pub fn keywords(self) -> &'static [&'static str] {
        match self {
            Self::Glsl => GLSL_KEYWORDS,
            Self::Hlsl => HLSL_KEYWORDS,
            Self::Wgsl => WGSL_KEYWORDS,
        }
    }

    pub fn types(self) -> &'static [&'static str] {
        match self {
            Self::Glsl => GLSL_TYPES,
            Self::Hlsl => HLSL_TYPES,
            Self::Wgsl => WGSL_TYPES,
        }
    }

    pub fn builtins(self) -> &'static [&'static str] {
        match self {
            Self::Glsl => GLSL_BUILTINS,
            Self::Hlsl => HLSL_BUILTINS,
            Self::Wgsl => WGSL_BUILTINS,
        }
    }

    pub fn atoms(self) -> &'static [&'static str] {
        &["true", "false"]
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Glsl => "GLSL",
            Self::Hlsl => "HLSL",
            Self::Wgsl => "WGSL",
        }
    }
}

const GLSL_KEYWORDS: &[&str] = &[
    "attribute", "varying", "uniform", "layout", "location", "binding", "set", "in", "out",
    "inout", "centroid", "flat", "smooth", "noperspective", "patch", "sample", "invariant",
    "precise", "coherent", "restrict", "readonly", "writeonly", "volatile", "const", "precision",
    "highp", "mediump", "lowp", "discard", "return", "break", "continue", "do", "for", "while",
    "if", "else", "switch", "case", "default", "struct", "subroutine", "void", "true", "false",
    "sizeof", "typedef", "union", "enum", "goto",
];

const GLSL_TYPES: &[&str] = &[
    "void", "bool", "int", "uint", "float", "double", "vec2", "vec3", "vec4", "bvec2", "bvec3",
    "bvec4", "ivec2", "ivec3", "ivec4", "uvec2", "uvec3", "uvec4", "dvec2", "dvec3", "dvec4",
    "mat2", "mat3", "mat4", "mat2x2", "mat2x3", "mat2x4", "mat3x2", "mat3x3", "mat3x4",
    "mat4x2", "mat4x3", "mat4x4", "dmat2", "dmat3", "dmat4", "sampler1D", "sampler2D",
    "sampler3D", "samplerCube", "sampler2DArray", "samplerCubeArray", "samplerBuffer",
    "isampler1D", "isampler2D", "isampler3D", "usampler2D", "sampler2DShadow",
    "samplerCubeShadow", "image1D", "image2D", "image3D", "imageCube", "image2DArray",
    "iimage2D", "uimage2D", "atomic_uint",
];

const GLSL_BUILTINS: &[&str] = &[
    "gl_Position", "gl_PointSize", "gl_VertexID", "gl_InstanceID", "gl_FragCoord", "gl_FrontFacing",
    "gl_PointCoord", "gl_FragDepth", "gl_FragColor", "gl_TexCoord", "gl_Layer", "gl_ViewportIndex",
    "gl_ModelViewMatrix", "gl_ProjectionMatrix", "gl_NormalMatrix", "gl_ModelViewProjectionMatrix",
    "radians", "degrees", "sin", "cos", "tan", "asin", "acos", "atan", "sinh", "cosh", "tanh",
    "pow", "exp", "log", "exp2", "log2", "sqrt", "inversesqrt", "abs", "sign", "floor", "trunc",
    "round", "ceil", "fract", "mod", "min", "max", "clamp", "mix", "step", "smoothstep", "isnan",
    "isinf", "length", "distance", "dot", "cross", "normalize", "faceforward", "reflect", "refract",
    "matrixCompMult", "outerProduct", "transpose", "determinant", "inverse", "lessThan",
    "lessThanEqual", "greaterThan", "greaterThanEqual", "equal", "notEqual", "any", "all", "not",
    "texture", "textureProj", "textureLod", "textureOffset", "texelFetch", "textureSize",
    "textureGrad", "dFdx", "dFdy", "fwidth", "interpolateAtCentroid", "interpolateAtSample",
    "atomicAdd", "atomicCounterIncrement", "barrier", "memoryBarrier",
];

const HLSL_KEYWORDS: &[&str] = &[
    "cbuffer", "tbuffer", "register", "packoffset", "groupshared", "static", "const", "uniform",
    "extern", "shared", "nointerpolation", "linear", "centroid", "precise", "inline", "void",
    "return", "break", "continue", "do", "for", "while", "if", "else", "switch", "case", "default",
    "discard", "struct", "class", "interface", "enum", "typedef", "template", "namespace",
    "technique", "technique10", "technique11", "pass", "compile", "sampler", "true", "false",
    "NULL", "this", "new", "delete",
];

const HLSL_TYPES: &[&str] = &[
    "bool", "int", "uint", "half", "float", "double", "char", "byte", "short", "long",
    "min16float", "min10float", "min16int", "min12int", "min16uint", "void", "vector", "matrix",
    "float2", "float3", "float4", "float2x2", "float3x3", "float4x4", "half2", "half3", "half4",
    "int2", "int3", "int4", "uint2", "uint3", "uint4", "bool2", "bool3", "bool4", "double2",
    "double3", "double4", "Texture1D", "Texture2D", "Texture3D", "TextureCube", "Texture2DArray",
    "RWTexture1D", "RWTexture2D", "RWTexture3D", "StructuredBuffer", "RWStructuredBuffer",
    "ByteAddressBuffer", "RWByteAddressBuffer", "AppendStructuredBuffer", "ConsumeStructuredBuffer",
    "SamplerState", "SamplerComparisonState", "InputPatch", "OutputPatch", "PointStream",
    "LineStream", "TriangleStream",
];

const HLSL_BUILTINS: &[&str] = &[
    "SV_POSITION", "SV_Target", "SV_VertexID", "SV_InstanceID", "SV_PrimitiveID", "SV_Depth",
    "abs", "acos", "all", "any", "asin", "atan", "atan2", "ceil", "clamp", "cos", "cosh", "cross",
    "degrees", "determinant", "distance", "dot", "exp", "exp2", "floor", "fmod", "frac", "frexp",
    "ldexp", "length", "lerp", "log", "log10", "max", "min", "modf", "mul", "normalize", "pow",
    "radians", "reflect", "refract", "round", "rsqrt", "saturate", "sign", "sin", "sinh",
    "smoothstep", "sqrt", "step", "tan", "tanh", "transpose", "Texture2D.Sample", "tex2D",
    "tex2Dlod", "InterlockedAdd", "WaveActiveSum", "WaveActiveMax",
];

const WGSL_KEYWORDS: &[&str] = &[
    "alias", "break", "case", "const", "const_assert", "continue", "continuing", "default",
    "discard", "else", "enable", "false", "fn", "for", "if", "let", "loop", "override", "requires",
    "return", "struct", "switch", "true", "var", "while", "_", "workgroup_size", "diagnostic",
];

const WGSL_TYPES: &[&str] = &[
    "i32", "u32", "f32", "f16", "bool", "vec2", "vec3", "vec4", "vec2i", "vec2u", "vec2f",
    "vec3i", "vec3u", "vec3f", "vec4i", "vec4u", "vec4f", "mat2x2", "mat2x3", "mat2x4",
    "mat3x2", "mat3x3", "mat3x4", "mat4x2", "mat4x3", "mat4x4", "mat2x2f", "mat3x3f", "mat4x4f",
    "array", "atomic", "ptr", "sampler", "sampler_comparison", "texture_1d", "texture_2d",
    "texture_2d_array", "texture_3d", "texture_cube", "texture_cube_array", "texture_depth_2d",
    "texture_storage_1d", "texture_storage_2d", "texture_storage_3d",
];

const WGSL_BUILTINS: &[&str] = &[
    "abs", "acos", "acosh", "asin", "asinh", "atan", "atanh", "atan2", "ceil", "clamp", "cos",
    "cosh", "cross", "degrees", "determinant", "distance", "dot", "exp", "exp2", "faceForward",
    "floor", "fma", "fract", "inverseSqrt", "ldexp", "length", "log", "log2", "max", "min", "mix",
    "modf", "normalize", "pow", "quantizeToF16", "radians", "reflect", "refract", "round", "saturate",
    "sign", "sin", "sinh", "smoothstep", "sqrt", "step", "tan", "tanh", "transpose", "trunc",
    "all", "any", "select", "arrayLength", "bitcast", "countLeadingZeros", "countOneBits",
    "countTrailingZeros", "extractBits", "firstLeadingBit", "firstTrailingBit", "insertBits",
    "reverseBits", "textureSample", "textureSampleLevel", "textureSampleCompare", "textureLoad",
    "textureStore", "textureDimensions", "textureSize", "workgroupBarrier", "storageBarrier",
    "dpdx", "dpdy", "fwidth",
];

pub struct Snippet {
    pub label: &'static str,
    pub insert: &'static str,
    pub detail: &'static str,
}

const GLSL_SNIPPETS: &[Snippet] = &[
    Snippet {
        label: "vmain",
        insert: "void main() {\n    gl_Position = vec4(${1:position}, 1.0);\n$0\n}",
        detail: "GLSL vertex shader entry point",
    },
    Snippet {
        label: "fmain",
        insert: "out vec4 ${1:fragColor};\nvoid main() {\n    ${1:fragColor} = vec4(${2:color}, 1.0);\n$0\n}",
        detail: "GLSL fragment shader entry point",
    },
    Snippet {
        label: "uniform",
        insert: "layout(location = ${1:0}) uniform ${2:mat4} ${3:name};\n$0",
        detail: "Uniform declaration with layout qualifier",
    },
    Snippet {
        label: "inout",
        insert: "layout(location = ${1:0}) ${2:in} ${3:vec3} ${4:name};\n$0",
        detail: "Shader stage input/output variable",
    },
    Snippet {
        label: "gstruct",
        insert: "struct ${1:Name} {\n    ${2:vec3} ${3:field};\n};\n$0",
        detail: "GLSL struct",
    },
    Snippet {
        label: "gfunc",
        insert: "${1:vec4} ${2:name}(${3:vec3 p}) {\n    $0\n    return ${4:vec4(0.0)};\n}",
        detail: "GLSL function",
    },
    Snippet {
        label: "gloop",
        insert: "for (int ${1:i} = 0; ${1:i} < ${2:count}; ${1:i}++) {\n    $0\n}",
        detail: "for loop",
    },
];

const HLSL_SNIPPETS: &[Snippet] = &[
    Snippet {
        label: "vsmain",
        insert: "${1:float4} ${2:VS_MAIN}(${3:float3 pos} : POSITION) : SV_POSITION {\n    $0\n    return float4(${3:pos}, 1.0);\n}",
        detail: "HLSL vertex shader entry point",
    },
    Snippet {
        label: "psmain",
        insert: "${1:float4} ${2:PS_MAIN}(${3:float4 color} : SV_Target) : SV_Target {\n    $0\n    return ${3:color};\n}",
        detail: "HLSL pixel shader entry point",
    },
    Snippet {
        label: "cbuffer",
        insert: "cbuffer ${1:Constants} : register(b${2:0}) {\n    ${3:float4x4} ${4:matrix};\n};\n$0",
        detail: "Constant buffer",
    },
    Snippet {
        label: "sampler2d",
        insert: "Texture2D ${1:tex} : register(t${2:0});\nSamplerState ${3:samp} : register(s${2:0});\n$0",
        detail: "Texture and sampler pair",
    },
    Snippet {
        label: "hstruct",
        insert: "struct ${1:VS_INPUT} {\n    ${2:float4} ${3:position} : POSITION;\n};\n$0",
        detail: "HLSL struct with semantic",
    },
    Snippet {
        label: "technique",
        insert: "technique ${1:Main} {\n    pass ${2:P0} {\n        VertexShader = compile vs_5_0 ${3:VS_MAIN}();\n        PixelShader  = compile ps_5_0 ${4:PS_MAIN}();\n    }\n}\n$0",
        detail: "Effect technique and pass",
    },
];

const WGSL_SNIPPETS: &[Snippet] = &[
    Snippet {
        label: "vs_main",
        insert: "@vertex\nfn ${1:vs_main}(@builtin(vertex_index) ${2:index}: u32) -> @builtin(position) vec4f {\n    $0\n    return vec4f(0.0, 0.0, 0.0, 1.0);\n}",
        detail: "WGSL vertex shader entry point",
    },
    Snippet {
        label: "fs_main",
        insert: "@fragment\nfn ${1:fs_main}(@builtin(position) ${2:pos}: vec4f) -> @location(0) vec4f {\n    $0\n    return vec4f(1.0);\n}",
        detail: "WGSL fragment shader entry point",
    },
    Snippet {
        label: "wstruct",
        insert: "struct ${1:VertexOutput} {\n    @builtin(position) ${2:position}: vec4f,\n    @location(0) ${3:uv}: vec2f,\n};\n$0",
        detail: "WGSL struct with attributes",
    },
    Snippet {
        label: "wuniform",
        insert: "@group(${1:0}) @binding(${2:0})\nvar<uniform> ${3:uniforms}: ${4:Uniforms};\n$0",
        detail: "Uniform binding declaration",
    },
    Snippet {
        label: "wfn",
        insert: "fn ${1:name}(${2:arg}: ${3:f32}) -> ${4:f32} {\n    $0\n    return ${2:arg};\n}",
        detail: "WGSL function",
    },
    Snippet {
        label: "wloop",
        insert: "for (var ${1:i} = 0u; ${1:i} < ${2:count}; ${1:i}++) {\n    $0\n}",
        detail: "WGSL for loop",
    },
];

pub fn snippets(lang: Lang) -> &'static [Snippet] {
    match lang {
        Lang::Glsl => GLSL_SNIPPETS,
        Lang::Hlsl => HLSL_SNIPPETS,
        Lang::Wgsl => WGSL_SNIPPETS,
    }
}

/// Short Markdown description used by the hover provider.
pub fn doc(lang: Lang, word: &str) -> Option<String> {
    let common = match word {
        "true" | "false" => Some(format!("`{word}` — boolean literal in {}.", lang.name())),
        "return" => Some("`return` — exits the current function, optionally with a value.".into()),
        "if" => Some("`if` — conditional branch.".into()),
        "else" => Some("`else` — alternative branch of an `if`.".into()),
        "for" => Some("`for` — counted loop.".into()),
        "while" => Some("`while` — condition-controlled loop.".into()),
        "break" => Some("`break` — exits the innermost loop or switch.".into()),
        "continue" => Some("`continue` — skips to the next loop iteration.".into()),
        "discard" => Some("`discard` — aborts the current fragment.".into()),
        "struct" => Some("`struct` — declares a composite type.".into()),
        "const" => Some("`const` — a compile-time constant.".into()),
        "uniform" => Some("`uniform` — value shared by all invocations, supplied by the host.".into()),
        "in" => Some("`in` — shader stage input.".into()),
        "out" => Some("`out` — shader stage output.".into()),
        "inout" => Some("`inout` — input/output parameter or varying.".into()),
        "float" => Some("`float` — 32-bit floating point scalar.".into()),
        "vec2" => Some("`vec2` — two-component floating point vector.".into()),
        "vec3" => Some("`vec3` — three-component floating point vector.".into()),
        "vec4" => Some("`vec4` — four-component floating point vector.".into()),
        "mat4" => Some("`mat4` — 4x4 floating point matrix.".into()),
        "sin" | "cos" | "tan" => Some(format!("`{word}()` — trigonometric intrinsic in {}.", lang.name())),
        "sqrt" => Some("`sqrt()` — square root of a scalar or vector.".into()),
        "normalize" => Some("`normalize()` — returns a vector with the same direction and unit length.".into()),
        "dot" => Some("`dot()` — dot product of two vectors.".into()),
        "cross" => Some("`cross()` — cross product of two 3D vectors.".into()),
        "mix" => Some("`mix()` — linear interpolation between two values.".into()),
        "clamp" => Some("`clamp()` — constrains a value to a range.".into()),
        "smoothstep" => Some("`smoothstep()` — Hermite interpolation between two edges.".into()),
        "texture" | "textureSample" => Some(format!("`{word}()` — samples a texture.")),
        _ => None,
    };
    if common.is_some() {
        return common;
    }

    if lang.keywords().contains(&word) {
        return Some(format!("`{word}` — {} keyword.", lang.name()));
    }
    if lang.types().contains(&word) {
        return Some(format!("`{word}` — {} type.", lang.name()));
    }
    if lang.builtins().contains(&word) {
        return Some(format!("`{word}` — {} built-in function or variable.", lang.name()));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_lang_has_data() {
        for lang in [Lang::Glsl, Lang::Hlsl, Lang::Wgsl] {
            assert!(!lang.keywords().is_empty());
            assert!(!lang.types().is_empty());
            assert!(!lang.builtins().is_empty());
            assert!(!snippets(lang).is_empty());
        }
    }

    #[test]
    fn ids_map_to_languages() {
        assert_eq!(Lang::from_id("glsl"), Lang::Glsl);
        assert_eq!(Lang::from_id("hlsl"), Lang::Hlsl);
        assert_eq!(Lang::from_id("wgsl"), Lang::Wgsl);
        assert_eq!(Lang::from_id("unknown"), Lang::Glsl);
    }
}
