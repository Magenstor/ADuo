// Stands in for the only use the gpui-kit driver makes of ffmpeg:
// raw RGBA frames on standard input, one H.264 .mp4 out.
import Accelerate
import AVFoundation

func fail(_ message: String) -> Never {
    FileHandle.standardError.write(Data("ffmpeg stand-in: \(message)\n".utf8))
    exit(1)
}

let args = CommandLine.arguments
if args.contains("-version") { exit(0) }

func value(after flag: String) -> String {
    guard let ix = args.firstIndex(of: flag), ix + 1 < args.count else { fail("missing \(flag)") }
    return args[ix + 1]
}

let size = value(after: "-s").split(separator: "x").compactMap { Int($0) }
guard size.count == 2, let fps = Int32(value(after: "-framerate")) else { fail("bad size or rate") }
let (width, height) = (size[0], size[1])
let path = args[args.count - 1].replacingOccurrences(of: "file:", with: "")
guard path.hasSuffix(".mp4") else { fail("only .mp4 is supported") }

let url = URL(fileURLWithPath: path)
try? FileManager.default.removeItem(at: url)
let writer = try AVAssetWriter(outputURL: url, fileType: .mp4)
let input = AVAssetWriterInput(mediaType: .video, outputSettings: [
    AVVideoCodecKey: AVVideoCodecType.h264,
    AVVideoWidthKey: width / 2 * 2,
    AVVideoHeightKey: height / 2 * 2,
])
let adaptor = AVAssetWriterInputPixelBufferAdaptor(assetWriterInput: input, sourcePixelBufferAttributes: [
    kCVPixelBufferPixelFormatTypeKey as String: kCVPixelFormatType_32BGRA,
    kCVPixelBufferWidthKey as String: width,
    kCVPixelBufferHeightKey as String: height,
])
writer.add(input)
guard writer.startWriting() else { fail("\(String(describing: writer.error))") }
writer.startSession(atSourceTime: .zero)

var frame = [UInt8](repeating: 0, count: width * height * 4)
var count: Int64 = 0
while fread(&frame, 1, frame.count, stdin) == frame.count {
    while !input.isReadyForMoreMediaData && writer.status == .writing { usleep(1000) }
    var created: CVPixelBuffer?
    guard let pool = adaptor.pixelBufferPool,
          CVPixelBufferPoolCreatePixelBuffer(nil, pool, &created) == kCVReturnSuccess,
          let buffer = created else { fail("no pixel buffer") }
    CVPixelBufferLockBaseAddress(buffer, [])
    frame.withUnsafeMutableBytes { bytes in
        var source = vImage_Buffer(data: bytes.baseAddress, height: vImagePixelCount(height),
                                   width: vImagePixelCount(width), rowBytes: width * 4)
        var target = vImage_Buffer(data: CVPixelBufferGetBaseAddress(buffer), height: vImagePixelCount(height),
                                   width: vImagePixelCount(width), rowBytes: CVPixelBufferGetBytesPerRow(buffer))
        _ = vImagePermuteChannels_ARGB8888(&source, &target, [2, 1, 0, 3], vImage_Flags(kvImageNoFlags))
    }
    CVPixelBufferUnlockBaseAddress(buffer, [])
    guard adaptor.append(buffer, withPresentationTime: CMTime(value: count, timescale: fps)) else {
        fail("\(String(describing: writer.error))")
    }
    count += 1
}
input.markAsFinished()
writer.endSession(atSourceTime: CMTime(value: count, timescale: fps))
let done = DispatchSemaphore(value: 0)
writer.finishWriting { done.signal() }
done.wait()
if writer.status != .completed { fail("\(String(describing: writer.error))") }
