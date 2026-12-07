#version 460 core

layout(location = 0) in vec3 position;
layout(location = 1) in vec4 color;

layout(location = 0) out vec4 vColor;

uniform mat4 model;
uniform mat4 view;
uniform mat4 proj;

void main() {
    vec4 aPos = vec4(position, 1.0);
    gl_Position = proj * view * model * aPos;
    vColor = color;
}