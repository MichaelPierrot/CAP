// Adresse du banc sur l’entrée standard. Aucune image ni adresse écrite sur disque.
import Foundation
import CoreImage
import CoreImage.CIFilterBuiltins

guard let adresse = readLine(), adresse.utf8.count < 150,
      adresse.range(of: #"^http:[/]{2}127[.]0[.]0[.]1:[0-9]{1,5}/#[0-9a-zA-Z_-]{32}$"#,
                    options: .regularExpression) != nil,
      let port = URL(string: adresse)?.port, (1...65535).contains(port) else { exit(1) }
let filtre = CIFilter.qrCodeGenerator()
filtre.message = Data(adresse.utf8)
filtre.correctionLevel = "M"
guard let sortie = filtre.outputImage else { exit(2) }
let blanc = CIImage(color: .white).cropped(to: sortie.extent.insetBy(dx: -4, dy: -4))
let qr = sortie.composited(over: blanc)
let ctx = CIContext(options: [.useSoftwareRenderer: true])
let cote = Int(qr.extent.width)
var pixels = [UInt8](repeating: 255, count: cote * cote)
ctx.render(qr, toBitmap: &pixels, rowBytes: cote, bounds: qr.extent, format: .L8,
           colorSpace: CGColorSpaceCreateDeviceGray())
let image = CIImage(bitmapData: Data(pixels), bytesPerRow: cote,
                    size: CGSize(width: cote, height: cote), format: .L8,
                    colorSpace: CGColorSpaceCreateDeviceGray())
let grand = image.transformed(by: CGAffineTransform(scaleX: 10, y: 10))
let lecteur = CIDetector(ofType: CIDetectorTypeQRCode, context: ctx,
                         options: [CIDetectorAccuracy: CIDetectorAccuracyHigh])
guard let codes = lecteur?.features(in: grand), codes.count == 1,
      let lu = (codes.first as? CIQRCodeFeature)?.messageString, lu == adresse else { exit(3) }
let lignes = (0..<cote).reversed().map { y in
    (0..<cote).map { x in pixels[y*cote+x] < 128 ? "1" : "0" }.joined()
}
let resultat = try JSONSerialization.data(withJSONObject: ["adresse": lu, "lignes": lignes])
FileHandle.standardOutput.write(resultat)
