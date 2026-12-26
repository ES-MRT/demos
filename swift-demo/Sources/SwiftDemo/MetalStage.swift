import MetalKit
import SwiftUI

/// Something that draws itself with Metal. The page owns it and changes its properties directly.
protocol MetalScene: AnyObject {
    /// Compiles the shaders and makes the pipelines. Called once, before the first frame.
    func setUp(_ gpu: GPU) throws
    /// Encodes one frame. `delta` is the time since the last one, at most 1/20 s.
    func draw(in view: MTKView, commands: MTLCommandBuffer, delta: Float)
}

/// The graphics processor and shortcuts to compile for it.
/// Shaders are strings compiled at launch: a package built from the command line cannot count on
/// the Metal toolchain, a separate download in Xcode 26 and later.
struct GPU {
    static let pixelFormat = MTLPixelFormat.bgra8Unorm
    let device: MTLDevice

    func library(_ source: String) throws -> MTLLibrary {
        try device.makeLibrary(source: Self.prelude + source, options: nil)
    }

    /// A pipeline that runs `fragment` for every pixel, or for the triangles `vertex` makes.
    func render(
        _ library: MTLLibrary, vertex: String = "fullScreen", fragment: String,
        format: MTLPixelFormat = pixelFormat, blending: Bool = false
    ) throws -> MTLRenderPipelineState {
        let descriptor = MTLRenderPipelineDescriptor()
        descriptor.vertexFunction = library.makeFunction(name: vertex)
        descriptor.fragmentFunction = library.makeFunction(name: fragment)
        guard let color = descriptor.colorAttachments[0] else { throw GPUError.missing("color attachment") }
        color.pixelFormat = format
        if blending {  // Premultiplied alpha.
            color.isBlendingEnabled = true
            color.sourceRGBBlendFactor = .one
            color.sourceAlphaBlendFactor = .one
            color.destinationRGBBlendFactor = .oneMinusSourceAlpha
            color.destinationAlphaBlendFactor = .oneMinusSourceAlpha
        }
        return try device.makeRenderPipelineState(descriptor: descriptor)
    }

    func compute(_ library: MTLLibrary, _ name: String) throws -> MTLComputePipelineState {
        guard let function = library.makeFunction(name: name) else { throw GPUError.missing(name) }
        return try device.makeComputePipelineState(function: function)
    }

    func texture(
        _ width: Int, _ height: Int, _ format: MTLPixelFormat,
        usage: MTLTextureUsage = [.shaderRead, .shaderWrite, .renderTarget]
    ) throws -> MTLTexture {
        let descriptor = MTLTextureDescriptor.texture2DDescriptor(
            pixelFormat: format, width: max(1, width), height: max(1, height), mipmapped: false)
        descriptor.usage = usage
        descriptor.storageMode = .private
        guard let texture = device.makeTexture(descriptor: descriptor) else { throw GPUError.missing("texture") }
        return texture
    }

    /// `fullScreen` covers the view with one triangle; `uv` runs from the top left corner to (1, 1).
    private static let prelude = """
        #include <metal_stdlib>
        using namespace metal;
        struct Pixel { float4 position [[position]]; float2 uv; };
        vertex Pixel fullScreen(uint id [[vertex_id]]) {
            float2 uv = float2((id << 1) & 2, id & 2);
            return { float4(uv.x * 2 - 1, 1 - uv.y * 2, 0, 1), uv };
        }

        """
}

enum GPUError: Error { case missing(String) }

/// Shows a `MetalScene` and draws it for as long as it is on screen and not paused.
struct MetalStage: View {
    let scene: any MetalScene
    var isPaused = false
    @State private var failure: String?

    var body: some View {
        if let failure {
            ContentUnavailableView("This Demo Needs Metal", systemImage: "cpu", description: Text(failure))
        } else {
            MetalCanvas(scene: scene, isPaused: isPaused, failure: $failure)
        }
    }
}

private struct MetalCanvas: NSViewRepresentable {
    let scene: any MetalScene
    let isPaused: Bool
    @Binding var failure: String?

    func makeCoordinator() -> Renderer { Renderer(scene: scene) }

    func makeNSView(context: Context) -> MTKView {
        let view = MTKView()
        view.device = MTLCreateSystemDefaultDevice()
        view.colorPixelFormat = GPU.pixelFormat
        view.colorspace = CGColorSpace(name: CGColorSpace.sRGB)
        view.framebufferOnly = false
        view.clearColor = MTLClearColor(red: 0, green: 0, blue: 0, alpha: 0)
        view.layer?.isOpaque = false
        do {
            guard let device = view.device else { throw GPUError.missing("GPU") }
            try scene.setUp(GPU(device: device))
            context.coordinator.queue = device.makeCommandQueue()
            view.delegate = context.coordinator
        } catch {
            let message = "\(error)"
            Task { failure = message }
        }
        return view
    }

    func updateNSView(_ view: MTKView, context: Context) {
        view.enableSetNeedsDisplay = isPaused
        view.isPaused = isPaused
        if isPaused { view.needsDisplay = true }
    }

    static func dismantleNSView(_ view: MTKView, coordinator: Renderer) {
        view.isPaused = true
        view.delegate = nil
    }

    final class Renderer: NSObject, MTKViewDelegate {
        let scene: any MetalScene
        var queue: MTLCommandQueue?
        private var last = CACurrentMediaTime()

        init(scene: any MetalScene) { self.scene = scene }

        func mtkView(_ view: MTKView, drawableSizeWillChange size: CGSize) {}

        func draw(in view: MTKView) {
            guard view.drawableSize.width > 0, let commands = queue?.makeCommandBuffer() else { return }
            let now = CACurrentMediaTime()
            scene.draw(in: view, commands: commands, delta: Float(min(now - last, 1 / 20)))
            last = now
            if let drawable = view.currentDrawable { commands.present(drawable) }
            commands.commit()
        }
    }
}
