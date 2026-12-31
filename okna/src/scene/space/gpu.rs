//! OpenGL okna wykonuje tylko stałe programy renderera. Strona przekazuje geometrię i barwy.
use super::*;
use eframe::{
    egui_glow,
    glow::{self, HasContext},
};
use std::sync::{Arc, OnceLock};

const VERTEX: &str = r#"#version 330 core
layout(location=0) in vec3 position;
layout(location=1) in vec3 normal;
layout(location=2) in vec4 color;
layout(location=3) in vec2 uv;
layout(location=4) in float kind;
uniform vec3 eye, right, up, forward;
uniform vec2 scale;
out vec3 pos, norm;
out vec2 tex;
out vec4 ink;
flat out int mode;
void main(){
    vec3 d=position-eye;
    float z=dot(d,forward);
    gl_Position=vec4(vec2(dot(d,right),dot(d,up))*scale,1.0001*z-0.080004,z);
    pos=position; norm=normal; tex=uv; ink=color; mode=int(kind);
}
"#;
const FRAGMENT: &str = r#"#version 330 core
in vec3 pos,norm;
in vec2 tex;
in vec4 ink;
flat in int mode;
uniform vec3 eye, sunlight, sun, haze;
uniform vec2 fog;
uniform float ambient;
uniform int count;
uniform vec4 lights[32];
uniform vec3 colors[32];
uniform sampler2D picture;
out vec4 pixel;
void main(){
    vec4 c=ink;
    if(mode==0){
        vec3 n=normalize(norm);
        vec3 light=vec3(ambient)+sunlight*max(dot(n,sun),0.)*(1.-ambient);
        for(int i=0;i<count;i++){
            vec3 d=(lights[i].xyz-pos)*lights[i].w;
            float q=dot(d,d);
            if(q<1.) {
                float lambert=max(0.,dot(n,d)*inversesqrt(max(q,0.00001)));
                light+=colors[i]*(0.17+lambert)*2.8*(1.-q)*(1.-q)/(1.+6.*q);
            }
        }
        c.rgb*=light;
    } else if(mode==2){
        float r=length(tex*2.-1.);
        c*=(1.-smoothstep(0.,1.,r))*(0.28+0.72*exp(-16.*r*r));
    } else if(mode==3) {
        c*=texture(picture,tex);
    } else if(mode==4) {
        c*=texture(picture,tex/vec2(textureSize(picture,0))).a;
    }
    // Panele i iskry nie zapisują głębi. Przezroczyste piksele miesza sprzęt,
    // dzięki czemu test głębi może odrzucić zakryte powierzchnie przed oświetleniem.
    float mist=smoothstep(fog.x,fog.y,distance(eye,pos));
    c.rgb=mix(c.rgb,haze*c.a,mist);
    if(mode==2) c=vec4(c.rgb*(1.-mist),0.);
    pixel=c;
}
"#;

struct Pipeline {
    program: glow::Program,
    vao: glow::VertexArray,
    buffer: glow::Buffer,
}
impl Pipeline {
    fn new(gl: &glow::Context) -> Result<Self, String> {
        // Kontekst jest aktywny w wątku rysowania eframe. VAO opisuje wyłącznie [f32;13].
        unsafe {
            let program = gl.create_program()?;
            for (kind, src) in [(glow::VERTEX_SHADER, VERTEX), (glow::FRAGMENT_SHADER, FRAGMENT)] {
                let shader = gl.create_shader(kind)?;
                gl.shader_source(shader, src);
                gl.compile_shader(shader);
                if !gl.get_shader_compile_status(shader) {
                    let err = gl.get_shader_info_log(shader);
                    gl.delete_shader(shader);
                    gl.delete_program(program);
                    return Err(err);
                }
                gl.attach_shader(program, shader);
                gl.delete_shader(shader);
            }
            gl.link_program(program);
            if !gl.get_program_link_status(program) {
                let err = gl.get_program_info_log(program);
                gl.delete_program(program);
                return Err(err);
            }
            let vao = gl.create_vertex_array()?;
            let buffer = gl.create_buffer()?;
            gl.bind_vertex_array(Some(vao));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(buffer));
            let mut offset = 0;
            for (i, len) in [3, 3, 4, 2, 1].into_iter().enumerate() {
                gl.enable_vertex_attrib_array(i as u32);
                gl.vertex_attrib_pointer_f32(
                    i as u32,
                    len,
                    glow::FLOAT,
                    false,
                    size_of::<Vertex>() as i32,
                    offset,
                );
                offset += len * 4;
            }
            Ok(Self { program, vao, buffer })
        }
    }
    fn draw(&self, world: &Space, painter: &egui_glow::Painter, aspect: f32) {
        let gl = painter.gl();
        let loc = |key: &str| unsafe { gl.get_uniform_location(self.program, key) };
        let c = &world.camera;
        // Egui ustawia viewport, scissor i mieszanie premultiplikowane przed callbackiem.
        unsafe {
            gl.bind_vertex_array(Some(self.vao));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.buffer));
            gl.buffer_data_u8_slice(
                glow::ARRAY_BUFFER,
                bytemuck::cast_slice(&world.vertices),
                glow::STREAM_DRAW,
            );
            gl.use_program(Some(self.program));
            for (key, v) in [
                ("eye", c.eye),
                ("right", c.right),
                ("up", c.up),
                ("forward", c.forward),
                ("sun", world.sun.0),
                ("sunlight", world.sun.2),
                ("haze", world.fog.2),
            ] {
                gl.uniform_3_f32_slice(loc(key).as_ref(), &v.array());
            }
            gl.uniform_2_f32(loc("scale").as_ref(), c.focus / aspect, c.focus);
            gl.uniform_2_f32(loc("fog").as_ref(), world.fog.0, world.fog.1);
            gl.uniform_1_f32(loc("ambient").as_ref(), world.sun.1);
            gl.uniform_1_i32(loc("count").as_ref(), world.lights.len() as i32);
            if !world.lights.is_empty() {
                let lights: Vec<_> = world
                    .lights
                    .iter()
                    .flat_map(|(p, r, _)| [p.0, p.1, p.2, 1. / r])
                    .collect();
                let colors: Vec<_> = world.lights.iter().flat_map(|(_, _, c)| c.array()).collect();
                gl.uniform_4_f32_slice(loc("lights[0]").as_ref(), &lights);
                gl.uniform_3_f32_slice(loc("colors[0]").as_ref(), &colors);
            }
            gl.active_texture(glow::TEXTURE0);
            gl.uniform_1_i32(loc("picture").as_ref(), 0);
            gl.enable(glow::DEPTH_TEST);
            gl.depth_mask(true);
            gl.depth_func(glow::LEQUAL);
            gl.clear(glow::DEPTH_BUFFER_BIT);
            for b in &world.batches {
                gl.depth_mask(b.depth.is_none());
                if let Some(id) = b.texture {
                    let Some(tex) = painter.texture(id) else { continue };
                    gl.bind_texture(glow::TEXTURE_2D, Some(tex));
                }
                gl.draw_arrays(glow::TRIANGLES, b.start as i32, b.len as i32);
            }
            gl.depth_mask(true);
            gl.depth_func(glow::LESS);
            gl.disable(glow::DEPTH_TEST);
            gl.bind_vertex_array(None);
            gl.bind_buffer(glow::ARRAY_BUFFER, None);
        }
    }
}

type Cache = Arc<OnceLock<Result<Pipeline, String>>>;
impl Space {
    pub(super) fn paint(mut self, p: &Painter, area: Rect) {
        if self.vertices.is_empty() || !area.is_positive() {
            return;
        }
        self.batches.sort_by(|a, b| match (a.depth, b.depth) {
            (Some(x), Some(y)) => y.total_cmp(&x),
            _ => a.depth.is_some().cmp(&b.depth.is_some()),
        });
        // Jedna para buforów na kontekst, również po przeładowaniu i zmianie karty.
        let cache: Cache = p
            .ctx()
            .data_mut(|d| d.get_temp_mut_or_default::<Cache>(Id::unique("space.gl")).clone());
        if let Some(Err(e)) = cache.get() {
            p.text(
                area.center(),
                Align2::CENTER_CENTER,
                format!("Błąd grafiki 3D: {e}"),
                FontId::monospace(14.),
                Color32::WHITE,
            );
            return;
        }
        let callback = egui_glow::CallbackFn::new(move |_, painter| {
            if let Ok(pipeline) = cache.get_or_init(|| Pipeline::new(painter.gl())) {
                pipeline.draw(&self, painter, area.aspect_ratio());
            }
        });
        p.add(PaintCallback {
            rect: area,
            callback: Arc::new(callback),
        });
    }
}
