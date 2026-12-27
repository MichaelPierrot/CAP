UPDATE mission SET version=1
WHERE id='demo' AND etat='consultation' AND generation=1 AND version=0
  AND EXISTS(SELECT 1 FROM intention
WHERE operation='DEMO-DOC-01' AND executant='cap-pilote' AND generation=1 AND base=0 AND inventaire=?1 AND fin>unixepoch()+2)
