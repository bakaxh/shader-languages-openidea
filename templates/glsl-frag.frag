#version 450 core

layout(location = 0) in vec3 vNormal;
layout(location = 1) in vec2 vUV;

layout(location = 0) out vec4 fragColor;

layout(binding = 0) uniform sampler2D uAlbedo;

void main() {
    vec3 normal = normalize(vNormal);
    vec3 albedo = texture(uAlbedo, vUV).rgb;
    float diffuse = max(dot(normal, normalize(vec3(0.4, 0.8, 0.5))), 0.0);
    fragColor = vec4(albedo * (0.2 + 0.8 * diffuse), 1.0);
}
